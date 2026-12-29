use super::selected_registry;

pub fn selected_capability_digest() -> String {
    crate::v2::capability_digest::registry_capability_digest(&selected_registry())
}
