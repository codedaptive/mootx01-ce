use super::connection_passwords::connection_passwords;
use super::escape_at::escape_at;
use super::percent_decode::percent_decode;

pub(super) const REDACTED: &str = "[REDACTED]";

pub(crate) struct PostgresSecretForms {
    forms: Vec<String>,
}

impl PostgresSecretForms {
    pub(crate) fn new(connection_string: &str) -> Self {
        let mut forms = vec![connection_string.to_owned()];
        push_debug_forms(&mut forms, connection_string);
        for password in connection_passwords(connection_string) {
            push_password_forms(&mut forms, &password);
        }
        forms.retain(|form| !form.is_empty());
        forms.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
        forms.dedup();
        PostgresSecretForms { forms }
    }

    pub(crate) fn redact(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(next) = rest.chars().next() {
            match self.forms.iter().find(|form| rest.starts_with(form.as_str())) {
                Some(form) => {
                    out.push_str(REDACTED);
                    rest = &rest[form.len()..];
                }
                None => {
                    out.push(next);
                    rest = &rest[next.len_utf8()..];
                }
            }
        }
        out
    }
}

impl std::fmt::Debug for PostgresSecretForms {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PostgresSecretForms").finish_non_exhaustive()
    }
}

fn debug_inner(text: &str) -> String {
    let debug = format!("{text:?}");
    debug[1..debug.len() - 1].to_owned()
}

fn push_debug_forms(forms: &mut Vec<String>, form: &str) {
    let once = debug_inner(form);
    let twice = debug_inner(&once);
    forms.push(once);
    forms.push(twice);
}

fn push_password_forms(forms: &mut Vec<String>, password: &str) {
    if password.is_empty() {
        return;
    }
    let mut spellings = vec![password.to_owned()];
    let decoded = percent_decode(password);
    spellings.push(percent_encode(decoded.as_deref().unwrap_or(password)));
    if let Some(decoded) = decoded {
        spellings.push(decoded);
    }
    if password.contains('%') {
        spellings.push(lowercase_percent_hex(password));
    }
    for spelling in spellings {
        push_debug_forms(forms, &spelling);
        forms.push(spelling);
    }
}

fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn lowercase_percent_hex(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if escape_at(bytes, at).is_some() {
            out.extend([b'%', bytes[at + 1].to_ascii_lowercase(), bytes[at + 2].to_ascii_lowercase()]);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
