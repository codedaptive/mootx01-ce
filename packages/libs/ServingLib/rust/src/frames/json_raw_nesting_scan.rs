use super::json_value::JsonValue;
use super::json_value_error::JSONValueError;

pub struct JSONRawNestingScan;

impl JSONRawNestingScan {
    pub fn require_accepted_nesting(bytes: &[u8]) -> Result<(), JSONValueError> {
        let mut depth = 0usize;
        let mut in_string = false;
        let mut escaped = false;
        for &byte in bytes {
            if in_string {
                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if byte == b'"' {
                    in_string = false;
                }
                continue;
            }
            match byte {
                b'"' => in_string = true,
                b'[' | b'{' => {
                    depth += 1;
                    if depth > JsonValue::DEEPEST_ACCEPTED_NESTING {
                        return Err(JSONValueError::NestingTooDeep {
                            deepest_accepted: JsonValue::DEEPEST_ACCEPTED_NESTING,
                        });
                    }
                }
                b']' | b'}' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        Ok(())
    }
}
