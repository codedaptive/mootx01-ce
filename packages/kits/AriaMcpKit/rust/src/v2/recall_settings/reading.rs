/// One setting as the server holds it: the value in force, its origin, and
/// what the table holds now, kept only when it differs from the value in force
/// (a command may have run since serve start, or a row is refused); a server
/// takes the table at its next start.
pub(super) struct Reading {
    pub(super) value: &'static str,
    pub(super) origin: &'static str,
    pub(super) persisted: Option<&'static str>,
}
