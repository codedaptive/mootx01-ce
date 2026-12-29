use crate::mcp_stdio_client::McpClientError;
use crate::palace_drift_detector::PalaceDriftFinding;

/// Errors the pump raises that halt the run.
#[derive(Debug)]
pub enum PalacePumpError {
    /// The live MemPalace surface no longer matches the expected manifest. The
    /// pump writes NOTHING when this is raised (drift check runs first).
    DriftDetected(Vec<PalaceDriftFinding>),
    /// An MCP transport/protocol error.
    Client(McpClientError),
    /// A filesystem checkpoint error.
    Io(std::io::Error),
    /// A mapping/encode error while building a write.
    Mapping(String),
}

impl std::fmt::Display for PalacePumpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PalacePumpError::DriftDetected(findings) => {
                let joined = findings
                    .iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join("; ");
                write!(f, "MemPalace tool drift detected: {joined}")
            }
            PalacePumpError::Client(e) => write!(f, "{e}"),
            PalacePumpError::Io(e) => write!(f, "pump checkpoint I/O error: {e}"),
            PalacePumpError::Mapping(m) => write!(f, "pump mapping error: {m}"),
        }
    }
}

impl std::error::Error for PalacePumpError {}

impl From<McpClientError> for PalacePumpError {
    fn from(e: McpClientError) -> Self {
        PalacePumpError::Client(e)
    }
}
impl From<std::io::Error> for PalacePumpError {
    fn from(e: std::io::Error) -> Self {
        PalacePumpError::Io(e)
    }
}
