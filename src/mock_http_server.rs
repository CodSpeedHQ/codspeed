//! Local HTTP server for tests: it answers each request with a raw response the
//! test builds, and hands the requests back to the test.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{self, Receiver};

pub struct RecordedRequest {
    pub method: String,
    pub path: String,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

/// Serves the next `max_conns` connections with the raw response `respond`
/// builds for each request; an empty response closes the connection without
/// answering. Returns the base URL and the requests, each one received before
/// the client gets its response.
pub fn spawn(
    max_conns: usize,
    mut respond: impl FnMut(&RecordedRequest) -> Vec<u8> + Send + 'static,
) -> (String, Receiver<RecordedRequest>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    let (sender, requests) = mpsc::channel();

    std::thread::spawn(move || {
        for stream in listener.incoming().take(max_conns) {
            let mut stream = stream.unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());

            let mut request_line = String::new();
            reader.read_line(&mut request_line).unwrap();
            let mut parts = request_line.split_whitespace();
            let method = parts.next().unwrap().to_string();
            let path = parts.next().unwrap().to_string();

            let mut headers = BTreeMap::new();
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                let line = line.trim_end();
                if line.is_empty() {
                    break;
                }
                let (name, value) = line.split_once(':').unwrap();
                headers.insert(name.to_lowercase(), value.trim().to_string());
            }
            let content_length: usize = headers
                .get("content-length")
                .map_or(0, |value| value.parse().unwrap());
            let mut body = vec![0u8; content_length];
            reader.read_exact(&mut body).unwrap();

            let request = RecordedRequest {
                method,
                path,
                headers,
                body,
            };
            let response = respond(&request);
            let _ = sender.send(request);
            let _ = stream.write_all(&response);
        }
    });

    (base_url, requests)
}

/// Answers each connection with the next of `responses`.
pub fn spawn_scripted(responses: Vec<Vec<u8>>) -> (String, Receiver<RecordedRequest>) {
    let max_conns = responses.len();
    let mut responses = responses.into_iter();
    spawn(max_conns, move |_| responses.next().unwrap())
}

/// Raw response closing the connection after `body`. `extra_headers` holds
/// `"Name: value\r\n"` lines.
pub fn response(status: u16, extra_headers: &str, body: impl AsRef<[u8]>) -> Vec<u8> {
    let body = body.as_ref();
    let mut response = format!(
        "HTTP/1.1 {status} \r\n{extra_headers}Content-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    response.extend_from_slice(body);
    response
}
