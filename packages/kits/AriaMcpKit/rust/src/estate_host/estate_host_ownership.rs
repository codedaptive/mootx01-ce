/// Who ends the estate's life when the host stops. See the `estate_host` module docs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstateHostOwnership {
    /// The caller opened the estate and keeps it. Stop never closes the
    /// estate, and the host writes no marker even when one is configured.
    Caller,
    /// The host owns the estate. Start writes the marker (when configured),
    /// stop closes the estate and removes the marker.
    Host,
}
