/// Why a receipt could not be read. Swift twin: `ModelPackageReceiptError`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelPackageReceiptError {
    Unavailable(String),
    Invalid(String),
    Tampered(String),
}
