use std::env;

/// Expand `$VAR` and `${VAR}` references using the process environment.
///
/// Unknown variables and lone `$` characters are left untouched so that
/// literal strings keep working. `$$` is unescaped to a single `$`.
pub fn expand_env(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        if c != '$' {
            output.push(c);
            continue;
        }

        // `$$` is an escaped literal `$`
        if chars.peek() == Some(&'$') {
            chars.next();
            output.push('$');
            continue;
        }

        let braced = chars.peek() == Some(&'{');
        if braced {
            chars.next();
        }

        let mut name = String::new();
        if braced {
            let mut closed = false;
            for ch in chars.by_ref() {
                if ch == '}' {
                    closed = true;
                    break;
                }
                name.push(ch);
            }
            if !closed {
                output.push_str("${");
                output.push_str(&name);
                continue;
            }
        } else {
            while let Some(&ch) = chars.peek() {
                if ch.is_ascii_alphanumeric() || ch == '_' {
                    name.push(ch);
                    chars.next();
                } else {
                    break;
                }
            }
        }

        if name.is_empty() {
            output.push('$');
            if braced {
                output.push_str("{}");
            }
            continue;
        }

        match env::var(&name) {
            Ok(value) => output.push_str(&value),
            // Leave the reference as-is when the variable is unset
            Err(_) => {
                if braced {
                    output.push_str("${");
                    output.push_str(&name);
                    output.push('}');
                } else {
                    output.push('$');
                    output.push_str(&name);
                }
            }
        }
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_dollar_forms() {
        env::set_var("RUST_MOTD_EXPAND_TEST", "alice");
        assert_eq!(expand_env("$RUST_MOTD_EXPAND_TEST"), "alice");
        assert_eq!(expand_env("${RUST_MOTD_EXPAND_TEST}"), "alice");
        assert_eq!(
            expand_env("prefix-$RUST_MOTD_EXPAND_TEST-suffix"),
            "prefix-alice-suffix"
        );
    }

    #[test]
    fn leaves_unknown_and_escaped_untouched() {
        assert_eq!(
            expand_env("$RUST_MOTD_DOES_NOT_EXIST"),
            "$RUST_MOTD_DOES_NOT_EXIST"
        );
        assert_eq!(
            expand_env("${RUST_MOTD_DOES_NOT_EXIST}"),
            "${RUST_MOTD_DOES_NOT_EXIST}"
        );
        assert_eq!(expand_env("$$"), "$");
        assert_eq!(expand_env("a$"), "a$");
    }
}
