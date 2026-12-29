use std::fmt;

/// Why the vendored sources did not yield an engine version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VendoredEngineVersionError {
    /// No `#define` line with a value names the define in the file.
    MissingDefine { name: String, file: String },
    /// The define's value does not parse as an `i32`.
    NotAnI32 { name: String, value: String, file: String },
}

impl fmt::Display for VendoredEngineVersionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingDefine { name, file } => write!(f, "#define {name} not found in {file}"),
            Self::NotAnI32 { name, value, file } => {
                write!(f, "#define {name} in {file} is {value}, not an i32")
            }
        }
    }
}

impl std::error::Error for VendoredEngineVersionError {}
