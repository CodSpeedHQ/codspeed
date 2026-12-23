use crate::prelude::*;

pub struct NameAndUri {
    pub(crate) name: String,
    pub(crate) uri: String,
    command: Vec<String>,
}

/// Maximum length for benchmark name to avoid excessively long URIs
/// Should be removed once we have structured metadata around benchmarks
const MAX_NAME_LENGTH: usize = 1024 - 100;

pub fn generate_name_and_uri(name: &Option<String>, command: &[String]) -> NameAndUri {
    let mut name = name.clone().unwrap_or_else(|| command.join(" "));
    if name.len() > MAX_NAME_LENGTH {
        warn!(
            "Benchmark name is too long ({} characters). Truncating to {} characters.",
            name.len(),
            MAX_NAME_LENGTH
        );
        name.truncate(name.floor_char_boundary(MAX_NAME_LENGTH));
    }

    let uri = format!("exec_harness::{name}");

    NameAndUri {
        name,
        uri,
        command: command.to_vec(),
    }
}

impl NameAndUri {
    pub fn print_executing(&self) {
        info!("Executing: {}", self.name);
        debug!("Command: {:?}", self.command);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::ascii("x".repeat(2000), "x".repeat(MAX_NAME_LENGTH))]
    // The limit falls in the middle of a two-byte character
    #[case::multi_byte(format!("a{}", "é".repeat(600)), format!("a{}", "é".repeat(461)))]
    fn test_long_name_is_truncated_in_name_and_uri(#[case] name: String, #[case] expected: String) {
        let result = generate_name_and_uri(&Some(name), &["true".to_string()]);

        assert_eq!(result.name, expected);
        assert_eq!(result.uri, format!("exec_harness::{expected}"));
    }
}
