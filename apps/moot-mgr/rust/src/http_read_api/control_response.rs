//! `ControlResponse`: a pre-encoded control-verb reply. Its constructors are in `control_response_constructors.rs`.

/// A pre-encoded control-verb response: the JSON body plus the `ok` flag that
/// picks the HTTP status code. The gated surfaces both call `apply_control` and
/// need ONE encode path even though different verbs return different result
/// shapes (`ControlResult` vs `EstateAdminResult`).
pub struct ControlResponse {
    /// Whether the verb succeeded (drives the HTTP status: 200 vs 400).
    pub ok: bool,
    /// The encoded JSON body (sorted-keys, compact).
    pub json: Vec<u8>,
}
