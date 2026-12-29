/// Lifecycle state of a tunnel — analogous to the drawer adjective
/// state but with a smaller closed set tailored to relationship rows.
/// Per spec § 5.6. Contiguous encoding; 4 used, 4 reserved. Undeclared
/// raws 4–7 decode to `Withdrawn`, never `Active` (LOCUSKIT_SPEC § B-8c).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum TunnelLifecycle {
    Active = 0,
    Proposed = 1,
    Superseded = 2,
    Withdrawn = 3,
}
