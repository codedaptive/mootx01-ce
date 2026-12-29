use crate::row_state::RowVerb;

/// The event names a verb may record besides its own token, closed and owned
/// by the gate. The gate checks the transition by verb and the event
/// stores the name, and readers key on the name (LocusKit's floor repair,
/// GeniusLocusKit's AuditBridge), so a name is an alias tied to the verb the
/// gate checked, never free text: a plain mutate cannot be recorded as a
/// demotion, an expunge or a grant. Registered: `Contest` →
/// `contestFromSourceRegrade`, LocusKit's source re-grade demotion; `Mutate` →
/// `regradeFromSource`, its re-grade through the gate (a mutate self-loop
/// keeping its stored name). Adding a name changes SUBSTRATELIB_SPEC § 5.3 in both ports.
pub fn recorded_event_names(verb: RowVerb) -> &'static [&'static str] {
    match verb {
        RowVerb::Contest => &["contestFromSourceRegrade"],
        RowVerb::Mutate => &["regradeFromSource"],
        _ => &[],
    }
}
