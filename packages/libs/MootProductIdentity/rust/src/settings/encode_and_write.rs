use super::write_atomically;
use std::io::{Error, ErrorKind};
use std::path::Path;

pub(super) fn encode_and_write(
    resolved: &Path,
    root: serde_json::Map<String, serde_json::Value>,
) -> std::io::Result<()> {
    let text = serde_json::to_string_pretty(&serde_json::Value::Object(root))
        .map_err(|_| Error::new(ErrorKind::InvalidData, "config.json could not be encoded"))?;
    write_atomically(resolved, text.as_bytes())
        .map_err(|e| Error::new(e.kind(), format!("config.json could not be written: {e}")))
}
