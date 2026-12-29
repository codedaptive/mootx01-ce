use super::mode::Mode;

impl Mode {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            Mode::Batched => "batched",
            Mode::Sequential => "sequential",
        }
    }
}
