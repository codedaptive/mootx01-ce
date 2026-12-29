#[derive(Debug)]
pub enum WindowsBaseAdoptionError {
    Io(std::io::Error),
}

impl std::fmt::Display for WindowsBaseAdoptionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for WindowsBaseAdoptionError {}

impl From<std::io::Error> for WindowsBaseAdoptionError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}
