#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JSONValueError {
    UnsupportedType(String),
    NestingTooDeep { deepest_accepted: usize },
    NotUtf8,
}

impl std::fmt::Display for JSONValueError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JSONValueError::UnsupportedType(name) => write!(f, "unsupported JSON type: {name}"),
            JSONValueError::NestingTooDeep { deepest_accepted } => {
                write!(f, "JSON nesting deeper than {deepest_accepted} levels")
            }
            JSONValueError::NotUtf8 => write!(f, "body is not plain UTF-8"),
        }
    }
}

impl std::error::Error for JSONValueError {}
