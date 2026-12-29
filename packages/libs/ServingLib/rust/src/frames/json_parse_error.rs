use super::json_value_error::JSONValueError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JSONParseError {
    Value(JSONValueError),
    Syntax(String),
}

impl From<JSONValueError> for JSONParseError {
    fn from(error: JSONValueError) -> Self {
        JSONParseError::Value(error)
    }
}

impl std::fmt::Display for JSONParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JSONParseError::Value(error) => error.fmt(f),
            JSONParseError::Syntax(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for JSONParseError {}
