//! `DrawerFill`: the provenance verdict of one hydrated drawer.

/// Provenance verdict returned by `structured_drawers_by_id` for each
/// hydrated drawer, from LocusKit's fail-closed decode of its provenance.
/// The partial-cue arm turns Restricted and Secret into the sensitivity
/// marker; keystones and trust-synthesis treat
/// only `Admissible` as carrying dense fields (indistinguishability rule).
pub(super) enum DrawerFill {
    /// Decoded Normal (raw 0) or Elevated (raw 16): content admissible.
    /// Carries raw fields; each call site applies its own display convention.
    Admissible {
        raw_subject: Option<String>,
        raw_content: String,
        event_time: String,
    },
    /// Decoded Restricted (raw 32). Partial-cue emits `RESTRICTED_MARKER`
    /// as the subject slot; `best_span` is absent.
    Restricted,
    /// Decoded Secret: raw 48 and every undeclared raw. Partial-cue emits
    /// `SECRET_MARKER` as the subject slot; `best_span` is absent.
    Secret,
}
