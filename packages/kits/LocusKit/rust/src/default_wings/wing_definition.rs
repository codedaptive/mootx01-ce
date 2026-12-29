/// A single default wing definition: name + its hint text.
/// Hint text is the wing's role description, stored verbatim in the
/// `AI_Charter_Hint` room so recalls against that wing surface its purpose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WingDefinition {
    /// The wing name (used as the node `display_name` for the wing node in the
    /// node-tree integrity `nodes` table).
    pub name: &'static str,
    /// The hint text (becomes `drawer.content` in the `AI_Charter_Hint` room).
    pub hint: &'static str,
}
