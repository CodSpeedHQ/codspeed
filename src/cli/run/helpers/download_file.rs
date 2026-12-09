use crate::binary_pins::PinnedBinary;
use crate::{prelude::*, request_client::DOWNLOAD_CLIENT};
use reqwest_retry::{RetryDecision, RetryPolicy, policies::ExponentialBackoff};
use std::path::Path;
use std::time::SystemTime;

use url::Url;

const DOWNLOAD_RETRY_COUNT: u32 = 5;

fn download_backoff() -> ExponentialBackoff {
    let builder = ExponentialBackoff::builder();
    #[cfg(test)]
    let builder = builder.retry_bounds(
        std::time::Duration::from_millis(1),
        std::time::Duration::from_millis(5),
    );
    #[cfg(not(test))]
    let builder = builder.retry_bounds(
        std::time::Duration::from_secs(1),
        std::time::Duration::from_secs(30),
    );
    builder.build_with_max_retries(DOWNLOAD_RETRY_COUNT)
}

enum AttemptError {
    Fatal(Error),
    Transient(Error),
}

async fn download_file(url: &Url, path: &Path) -> Result<(), AttemptError> {
    debug!("Downloading file: {url}");
    let response = DOWNLOAD_CLIENT
        .get(url.clone())
        .send()
        .await
        .map_err(|e| AttemptError::Transient(anyhow!(e)))?;

    // Any error status is retried: GitHub Releases answers HTTP 618 for an expired signed link,
    // and a new request to the release URL gets a fresh one.
    let status = response.status();
    if !status.is_success() {
        return Err(AttemptError::Transient(anyhow!("HTTP {status}")));
    }

    let content = response
        .bytes()
        .await
        .map_err(|e| AttemptError::Transient(anyhow!("Failed to read response: {e}")))?;
    let mut file = std::fs::File::create(path).map_err(|e| {
        AttemptError::Fatal(anyhow!("Failed to create file: {}, {}", path.display(), e))
    })?;
    std::io::copy(&mut content.as_ref(), &mut file).map_err(|e| {
        AttemptError::Fatal(anyhow!(
            "Failed to write to file: {}, {}",
            path.display(),
            e
        ))
    })?;
    Ok(())
}

async fn download_and_verify_once(
    url: &Url,
    expected_sha256: &str,
    path: &Path,
) -> Result<(), AttemptError> {
    download_file(url, path).await?;

    let actual = sha256::try_digest(path).map_err(|e| {
        AttemptError::Fatal(
            anyhow!(e).context(format!("failed to compute sha256 of {}", path.display())),
        )
    })?;

    if actual != expected_sha256 {
        let _ = std::fs::remove_file(path);
        return Err(AttemptError::Fatal(anyhow!(
            "Hash mismatch for {url}: expected {expected_sha256}, got {actual}. The downloaded file has been deleted."
        )));
    }

    debug!("Verified sha256 of {url}");
    Ok(())
}

async fn download_and_verify(url: &Url, expected_sha256: &str, path: &Path) -> Result<()> {
    let policy = download_backoff();
    let start = SystemTime::now();
    let mut n_past_retries = 0;

    loop {
        let error = match download_and_verify_once(url, expected_sha256, path).await {
            Ok(()) => return Ok(()),
            Err(AttemptError::Fatal(error)) => return Err(error),
            Err(AttemptError::Transient(error)) => error,
        };

        match policy.should_retry(start, n_past_retries) {
            RetryDecision::Retry { execute_after } => {
                let wait = execute_after
                    .duration_since(SystemTime::now())
                    .unwrap_or_default();
                warn!("Downloading {url} failed: {error}. Retrying in {wait:?}.");
                tokio::time::sleep(wait).await;
                n_past_retries += 1;
            }
            RetryDecision::DoNotRetry => {
                let hint = if url.host_str() == Some("github.com") {
                    "\nThis file is hosted on GitHub Releases. Re-run the job, and check https://www.githubstatus.com if it keeps failing."
                } else {
                    ""
                };
                bail!(
                    "Failed to download {url} after {} attempts: {error:#}.{hint}",
                    n_past_retries + 1
                );
            }
        }
    }
}

/// Download a `PinnedBinary` and verify its bytes against its pinned SHA-256.
pub async fn download_pinned_file(binary: PinnedBinary, path: &Path) -> Result<()> {
    let url_str = binary.url();
    let url = Url::parse(&url_str).context("failed to parse pinned URL")?;
    download_and_verify(&url, binary.sha256(), path).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock_http_server::{self, RecordedRequest, response};
    use std::sync::mpsc::Receiver;
    use tempfile::NamedTempFile;

    const GOOD_BODY: &[u8] = b"expected file content";
    const BAD_BODY: &[u8] = b"corrupted file content";

    fn spawn_file_server(responses: Vec<Vec<u8>>) -> (Url, Receiver<RecordedRequest>) {
        let (base_url, requests) = mock_http_server::spawn_scripted(responses);
        (Url::parse(&format!("{base_url}/file")).unwrap(), requests)
    }

    fn good_response() -> Vec<u8> {
        response(200, "", GOOD_BODY)
    }

    /// Closes the connection one byte short of the `Content-Length` it declares.
    fn truncated_response() -> Vec<u8> {
        let mut response = good_response();
        response.pop();
        response
    }

    #[tokio::test]
    async fn recovers_from_aborted_connection() {
        let (url, requests) = spawn_file_server(vec![Vec::new(), good_response()]);
        let file = NamedTempFile::new().unwrap();

        download_and_verify(&url, &sha256::digest(GOOD_BODY), file.path())
            .await
            .expect("download should recover from an aborted connection");

        assert_eq!(std::fs::read(file.path()).unwrap(), GOOD_BODY);
        assert_eq!(requests.try_iter().count(), 2);
    }

    #[tokio::test]
    async fn recovers_from_truncated_body() {
        let (url, requests) = spawn_file_server(vec![truncated_response(), good_response()]);
        let file = NamedTempFile::new().unwrap();

        download_and_verify(&url, &sha256::digest(GOOD_BODY), file.path())
            .await
            .expect("download should recover from a truncated response body");

        assert_eq!(std::fs::read(file.path()).unwrap(), GOOD_BODY);
        assert_eq!(requests.try_iter().count(), 2);
    }

    #[tokio::test]
    async fn fails_after_exhausting_retries_on_truncated_bodies() {
        let attempts = (DOWNLOAD_RETRY_COUNT + 1) as usize;
        let (url, requests) =
            spawn_file_server((0..attempts).map(|_| truncated_response()).collect());
        let file = NamedTempFile::new().unwrap();

        let error = download_and_verify(&url, &sha256::digest(GOOD_BODY), file.path())
            .await
            .expect_err("persistent truncated bodies should fail the download");

        let prefix = format!("Failed to download {url} after {attempts} attempts: ");
        assert!(
            error
                .to_string()
                .starts_with(&(prefix + "Failed to read response")),
            "unexpected error: {error}"
        );
        assert_eq!(requests.try_iter().count(), attempts);
    }

    #[tokio::test]
    async fn retries_server_errors_and_recovers() {
        let (url, requests) = spawn_file_server(vec![response(500, "", ""), good_response()]);
        let file = NamedTempFile::new().unwrap();

        download_and_verify(&url, &sha256::digest(GOOD_BODY), file.path())
            .await
            .expect("download should recover from a transient server error");

        assert_eq!(std::fs::read(file.path()).unwrap(), GOOD_BODY);
        assert_eq!(requests.try_iter().count(), 2);
    }

    #[tokio::test]
    async fn retries_any_error_status_and_recovers() {
        let (url, requests) = spawn_file_server(vec![
            response(618, "", ""),
            response(404, "", ""),
            good_response(),
        ]);
        let file = NamedTempFile::new().unwrap();

        download_and_verify(&url, &sha256::digest(GOOD_BODY), file.path())
            .await
            .expect("download should recover from error statuses");

        assert_eq!(std::fs::read(file.path()).unwrap(), GOOD_BODY);
        assert_eq!(requests.try_iter().count(), 3);
    }

    #[tokio::test]
    async fn does_not_retry_hash_mismatch() {
        let (url, requests) = spawn_file_server(vec![response(200, "", BAD_BODY)]);
        let file = NamedTempFile::new().unwrap();

        let error = download_and_verify(&url, &sha256::digest(GOOD_BODY), file.path())
            .await
            .expect_err("a hash mismatch should fail the download");

        assert!(
            error.to_string().contains("Hash mismatch"),
            "unexpected error: {error}"
        );
        assert_eq!(requests.try_iter().count(), 1);
        assert!(!file.path().exists(), "partial file should be deleted");
    }
}
