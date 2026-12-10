//! The shell form of a command line canon writes in its own tables and texts: the examples and `rejects` of the catalog
//! ([`crate::spec`]), the steps of `canon status` ([`crate::next`]) and the text of a human `next:` line.
//!
//! A step in an answer is `{operation, arguments}` (ATIP-0021 1.1) and holds no command line; canon's engine still says
//! its steps as the command a person types, and [`crate::next`] reads them back into steps. [`split_argv`] reads the
//! words out of such a line, [`quote`] writes a word into one, and [`has_placeholder`] tells a line that is runnable from
//! one that still holds a `<value>` only the caller knows.

/// `arg` as one shell word: itself when it has only safe characters, else single-quoted.
pub fn quote(arg: &str) -> String {
    if !arg.is_empty()
        && arg
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_./:=@,+".contains(&b))
    {
        arg.to_string()
    } else {
        format!("'{}'", arg.replace('\'', "'\\''"))
    }
}

/// Whether `command` still holds a `<placeholder>`: a `<` opening a word and a later `>`.
pub fn has_placeholder(command: &str) -> bool {
    command.match_indices('<').any(|(at, _)| {
        command[at + 1..].starts_with(|c: char| c.is_ascii_alphabetic())
            && command[at..].contains('>')
    })
}

/// `command` split into words the way a POSIX shell would, without expansion: whitespace separates; outside quotes a
/// backslash makes the next character literal (a backslash and a newline join the line, a lone backslash at the end
/// stays); single quotes keep everything; double quotes keep everything but `\"` and `\\`. `split_argv(join(words.map(quote)))`
/// is `words`.
pub fn split_argv(command: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut started = false;
    let mut chars = command.chars();
    while let Some(c) = chars.next() {
        match c {
            c if c.is_whitespace() => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            '\'' => {
                started = true;
                for q in chars.by_ref() {
                    if q == '\'' {
                        break;
                    }
                    word.push(q);
                }
            }
            '"' => {
                started = true;
                while let Some(q) = chars.next() {
                    match q {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some(e @ ('"' | '\\')) => word.push(e),
                            Some(other) => {
                                word.push('\\');
                                word.push(other);
                            }
                            None => word.push('\\'),
                        },
                        other => word.push(other),
                    }
                }
            }
            '\\' => match chars.next() {
                // A backslash and a newline join the line: both vanish and no word starts.
                Some('\n') => {}
                Some(escaped) => {
                    started = true;
                    word.push(escaped);
                }
                // A lone backslash at the end of the input stays a backslash.
                None => {
                    started = true;
                    word.push('\\');
                }
            },
            other => {
                started = true;
                word.push(other);
            }
        }
    }
    if started {
        words.push(word);
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quoted_word_splits_back_to_itself() {
        for word in [
            "plain",
            "",
            "a b",
            "it's",
            "a\"b",
            "$(x);y",
            "tab\there",
            "back\\slash",
            "line\nbreak",
            "<id>",
        ] {
            assert_eq!(split_argv(&quote(word)), [word], "{word:?}");
        }
    }

    #[test]
    fn split_argv_reads_shell_words() {
        assert_eq!(split_argv("  canon   status  "), ["canon", "status"]);
        assert_eq!(
            split_argv("canon x 'a b' \"c d\" e'f'\"g\""),
            ["canon", "x", "a b", "c d", "efg"]
        );
        assert_eq!(split_argv(r#"x "a \" \\ \n""#), ["x", r#"a " \ \n"#]);
        assert_eq!(split_argv("x '' y"), ["x", "", "y"]);
        assert_eq!(split_argv("a \\\n b"), ["a", "b"]);
    }

    #[test]
    fn a_placeholder_is_an_angle_word_with_a_closer() {
        assert!(has_placeholder(
            "canon evidence add --scenario <SCENARIO_ID>"
        ));
        assert!(!has_placeholder("canon gate check"));
        assert!(!has_placeholder("canon x < input"));
        assert!(!has_placeholder("canon x <a"));
    }
}
