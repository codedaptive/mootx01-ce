use crate::is_escaped_scalar;

pub(crate) fn is_plain_backup_name(name: &str) -> bool {
    !matches!(name, "" | "." | "..")
        && !name.chars().any(|ch| matches!(ch, '/' | '\\') || is_escaped_scalar(ch))
}
