#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct V2ToolAnnotations {
    pub read_only: bool,
    pub destructive: bool,
    pub open_world: bool,
}
