#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateAdapterLoad {
    Loaded,
    NotInstalled,
    Refused(String),
}
