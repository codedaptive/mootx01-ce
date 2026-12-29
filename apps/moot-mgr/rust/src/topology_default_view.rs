// topology_default_view.rs — TopologyDefaultView: the dashboard's known topology view ids
// and the rule that picks the default one. Twin of Swift TopologyDefaultView.

/// The known topology views and the fallback default.
pub struct TopologyDefaultView;

impl TopologyDefaultView {
    /// The view ids the dashboard serves.
    pub const VIEWS: &'static [&'static str] = &["b", "a"];
    /// The default when no known view is stored.
    pub const FALLBACK: &'static str = "b";

    /// Whether `id` is one of `VIEWS`.
    pub fn is_known(id: &str) -> bool {
        Self::VIEWS.contains(&id)
    }

    /// The stored view when it is known, else `FALLBACK`.
    pub fn resolve(stored: Option<&str>) -> &'static str {
        Self::VIEWS
            .iter()
            .copied()
            .find(|view| Some(*view) == stored)
            .unwrap_or(Self::FALLBACK)
    }
}
