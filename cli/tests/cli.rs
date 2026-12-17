use std::io::Write;
use std::process::{Command, Output, Stdio};

fn invoke(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_atto-migrate"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("launch tool");
    if let Err(error) = child
        .stdin
        .take()
        .expect("pipe stdin")
        .write_all(input.as_bytes())
    {
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }
    child.wait_with_output().expect("collect output")
}

fn check(args: &[&str], input: &str, code: i32, expected: &str) {
    let result = invoke(args, input);
    let stderr = String::from_utf8(result.stderr).expect("UTF-8 diagnostics");
    assert_eq!(result.status.code(), Some(code), "{stderr}");
    if code == 2 {
        assert!(
            result.stdout.is_empty(),
            "invalid input published partial stdout"
        );
        assert!(
            stderr.contains(expected),
            "expected {expected:?} in {stderr:?}"
        );
    } else {
        assert!(stderr.is_empty(), "{stderr}");
        assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
    }
}

#[test]
fn keeps_non_ascii_token_neighbors_and_escaped_quotes() {
    check(
        &["old", "new"],
        "old αold oldβ \"old\\\"old\"\n",
        0,
        "new αold oldβ \"old\\\"old\"\n",
    );
}

#[test]
fn rejects_unterminated_string() {
    check(&["old", "new"], "\"old\\", 2, "unterminated string");
}

#[test]
fn rejects_oversized_standard_input_before_parsing() {
    check(
        &["old", "renamed"],
        &" ".repeat(1024 * 1024 + 1),
        2,
        "input exceeds 1048576 bytes",
    );
}

#[test]
fn rejects_amplified_output() {
    let new_name = "x".repeat(256);
    let source = "old ".repeat(20_000);
    check(
        &["old", &new_name],
        &source,
        2,
        "migration output exceeds 4 MiB",
    );
}
