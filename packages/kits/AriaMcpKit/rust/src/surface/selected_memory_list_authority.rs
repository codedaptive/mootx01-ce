//! `SelectedMemoryListAuthority`: the memory list's authority, bound to the selected estate and the server identity.

pub(super) struct SelectedMemoryListAuthority<'a> {
    pub(super) registry: &'a crate::estate_registry::EstateRegistry,
}
