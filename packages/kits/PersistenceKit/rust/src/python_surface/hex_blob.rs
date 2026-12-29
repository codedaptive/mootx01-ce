use super::json_fields::JsonFields;
use crate::StorageResult;

pub(crate) struct HexBlob;

impl HexBlob {
    pub(crate) fn encode(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    pub(crate) fn decode(text: &str, path: &str) -> StorageResult<Vec<u8>> {
        if text.len() % 2 != 0 {
            return Err(JsonFields::refuse(path, "hex text has an odd length"));
        }
        text.as_bytes()
            .chunks(2)
            .map(|pair| match (nibble(pair[0]), nibble(pair[1])) {
                (Some(high), Some(low)) => Ok(high << 4 | low),
                _ => Err(JsonFields::refuse(path, "not a hex digit")),
            })
            .collect()
    }
}

fn nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}
