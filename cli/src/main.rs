mod input;
use std::io;
use std::process::ExitCode;

fn ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
fn valid(s: &str) -> bool {
    s.len() <= 256
        && s.bytes()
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
        } else if ident_byte(bytes[i]) || !bytes[i].is_ascii() {
            while i < bytes.len() && (ident_byte(bytes[i]) || !bytes[i].is_ascii()) {
                i += 1
            }
            if &bytes[start..i] == old.as_bytes() {
                if out.len() + new.len() > 4 * 1024 * 1024 {
                    return Err("migration output exceeds 4 MiB".into());
                }
                out.extend(new.as_bytes());
                continue;
            }
        } else {
            i += 1
        }
        if out.len() + i - start > 4 * 1024 * 1024 {
            return Err("migration output exceeds 4 MiB".into());
        }
        out.extend(&bytes[start..i]);
    }
    String::from_utf8(out).map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>();
    let args = match args {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let result = input::text(io::stdin().lock(), 1024 * 1024)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|input| run(&input, &args));
    match result {
        Ok(output) => {
            use std::io::Write;
            match std::io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("stdout: {error}");
                    ExitCode::from(2)
                }
            }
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
                include_str!("../../examples/input.txt"),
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
