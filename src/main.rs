use std::io::{self, Read};
use std::process::ExitCode;

fn ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
fn valid(s: &str) -> bool {
    s.bytes()
        .next()
        .is_some_and(|b| ident_byte(b) && !b.is_ascii_digit())
        && s.bytes().all(ident_byte)
}

fn run(input: &str, args: &[String]) -> Result<String, String> {
    let [old, new] = args else {
        return Err("usage: atto-migrate OLD NEW".into());
    };
    if !valid(old) || !valid(new) {
        return Err("expected ASCII identifiers".into());
    }
    let bytes = input.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let start = i;
        if bytes[i..].starts_with(b"//") {
            i += bytes[i..]
                .iter()
                .position(|b| *b == b'\n')
                .unwrap_or(bytes.len() - i);
        } else if bytes[i..].starts_with(b"/*") {
            i += 2;
            let mut nested = 1;
            while i < bytes.len() && nested > 0 {
                if bytes[i..].starts_with(b"/*") {
                    nested += 1;
                    i += 2
                } else if bytes[i..].starts_with(b"*/") {
                    nested -= 1;
                    i += 2
                } else {
                    i += 1
                }
            }
            if nested != 0 {
                return Err("unterminated block comment".into());
            }
        } else if matches!(bytes[i], b'\'' | b'"') {
            let quote = bytes[i];
            i += 1;
            while i < bytes.len() && bytes[i] != quote {
                i += if bytes[i] == b'\\' { 2 } else { 1 };
            }
            if i >= bytes.len() {
                return Err("unterminated string".into());
            }
            i += 1;
        } else if ident_byte(bytes[i]) {
            while i < bytes.len() && ident_byte(bytes[i]) {
                i += 1
            }
            if &bytes[start..i] == old.as_bytes() {
                out.extend(new.as_bytes());
                continue;
            }
        } else {
            i += 1
        }
        out.extend(&bytes[start..i]);
    }
    String::from_utf8(out).map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = String::new();
    let result = io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|_| run(&input, &args));
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(
            run(
                include_str!("../examples/input.txt"),
                &["old".to_owned(), "renamed".to_owned()]
            )
            .unwrap(),
            "val renamed = old_fn(\"old\"); // old\n/* old /* nested old */ */\nrenamed();\n"
        );
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("/* unterminated", &["old".to_owned(), "renamed".to_owned()]).is_err());
    }
}
