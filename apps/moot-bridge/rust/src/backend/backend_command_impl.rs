use super::{BackendCommand, BackendError};

impl BackendCommand {
    /// Parses a backend command string. Words are split on space, tab, LF and CR
    /// outside quotes, and quoting follows `tokenize`. The program must be a plain
    /// word (non-empty, not starting with `-`, no `=`), so an option or an
    /// assignment is never launched as the program.
    pub fn parse(command: &str) -> Result<BackendCommand, BackendError> {
        let words = tokenize(command)?;
        let mut env = Vec::new();
        let mut index = 0;
        while let Some((name, value)) = words.get(index).and_then(|word| env_assignment(word)) {
            env.push((name.to_string(), value.to_string()));
            index += 1;
        }
        let program = words
            .get(index)
            .ok_or_else(|| BackendError::Message("empty command: no program to launch".to_string()))?;
        if program.is_empty() || program.starts_with('-') || program.contains('=') {
            return Err(BackendError::Message(format!("invalid program name {program:?}")));
        }
        Ok(BackendCommand {
            env,
            program: program.clone(),
            args: words[index + 1..].to_vec(),
        })
    }
}

/// Splits a command string into words with shell-style quoting. Separators are
/// ASCII space, tab, LF and CR outside quotes; runs collapse, and leading or
/// trailing separators produce no word. Outside quotes a backslash escapes the
/// next character, whatever it is. Single quotes are literal up to the next single
/// quote. Double quotes escape only `"`, `\`, `$` and backtick; any other backslash
/// inside them is kept. Adjacent pieces join into one word, and `''` or `""` is an
/// empty word. Nothing is expanded: `$` and backtick are literal unless escaped.
fn tokenize(input: &str) -> Result<Vec<String>, BackendError> {
    let mut words = Vec::new();
    let mut word = String::new();
    // A word exists once a character or a quote opens it, so `''` is a word.
    let mut in_word = false;
    let mut chars = input.chars();
    while let Some(c) = chars.next() {
        match c {
            ' ' | '\t' | '\n' | '\r' => {
                if in_word {
                    words.push(std::mem::take(&mut word));
                    in_word = false;
                }
            }
            '\\' => {
                let escaped = chars.next().ok_or_else(trailing_backslash)?;
                word.push(escaped);
                in_word = true;
            }
            '\'' => {
                in_word = true;
                loop {
                    match chars.next() {
                        Some('\'') => break,
                        Some(literal) => word.push(literal),
                        None => return Err(unterminated_quote()),
                    }
                }
            }
            '"' => {
                in_word = true;
                loop {
                    match chars.next() {
                        Some('"') => break,
                        Some('\\') => {
                            match chars.next() {
                                Some(escaped @ ('"' | '\\' | '$' | '`')) => word.push(escaped),
                                Some(other) => {
                                    word.push('\\');
                                    word.push(other);
                                }
                                None => return Err(unterminated_quote()),
                            }
                        }
                        Some(literal) => word.push(literal),
                        None => return Err(unterminated_quote()),
                    }
                }
            }
            other => {
                word.push(other);
                in_word = true;
            }
        }
    }
    if in_word {
        words.push(word);
    }
    Ok(words)
}

/// Reads a word as an environment assignment. NAME matches `[A-Za-z_][A-Za-z0-9_]*`;
/// the value is everything after the first `=` and may be empty or contain `=`.
/// Any other word is not an assignment, so it becomes the program or an argument.
fn env_assignment(word: &str) -> Option<(&str, &str)> {
    let eq = word.find('=')?;
    let name = &word[..eq];
    let mut chars = name.chars();
    let starts_ok = matches!(chars.next(), Some(c) if c == '_' || c.is_ascii_alphabetic());
    if starts_ok && chars.all(|c| c == '_' || c.is_ascii_alphanumeric()) {
        Some((name, &word[eq + 1..]))
    } else {
        None
    }
}

fn unterminated_quote() -> BackendError {
    BackendError::Message("unterminated quote in backend command".to_string())
}

fn trailing_backslash() -> BackendError {
    BackendError::Message("trailing backslash in backend command".to_string())
}
