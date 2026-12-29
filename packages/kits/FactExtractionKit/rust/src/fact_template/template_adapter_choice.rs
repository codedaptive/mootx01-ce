#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateAdapterChoice {
    ServeBase,
    Serve(String),
    Unavailable(String),
}
