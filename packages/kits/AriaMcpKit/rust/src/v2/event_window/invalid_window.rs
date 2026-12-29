/// A bound that could not be read, naming the offending argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidWindow {
    pub path: &'static str,
    pub message: String,
}
