//! `SelectedDreamAuthority`: the dreaming cycle's authority, bound to the default estate.

pub(super) struct SelectedDreamAuthority<'a> { pub(super) registry: &'a crate::estate_registry::EstateRegistry, pub(super) now_millis: i64 }
