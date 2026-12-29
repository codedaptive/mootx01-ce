use super::json_value_error::JSONValueError;

pub struct JSONUTF8Gate;

impl JSONUTF8Gate {
    pub fn require_utf8(bytes: &[u8]) -> Result<(), JSONValueError> {
        if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) || bytes.contains(&0) {
            return Err(JSONValueError::NotUtf8);
        }
        std::str::from_utf8(bytes).map(|_| ()).map_err(|_| JSONValueError::NotUtf8)
    }
}
