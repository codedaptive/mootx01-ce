/// The global-modifiers help entry returned in the moot_help directory payload.
///
/// Documented once here at the directory level. Absent from every per-tool input
/// schema and per-operation help text (the documented-once contract). Pinned by
/// `Tests/Conformance/global_modifiers_help_fixture.json` in both ports.
pub const GLOBAL_MODIFIERS_HELP_TEXT: &str = "\
mode \u{2014} global modifier applied at the ARIA door before every operation decodes its arguments.\n\
Grammar: mode:\"Name\" sets the mode; mode:\"Name=Variant\" sets mode and variant; \
a bare name clears any prior variant for that mode; the last declaration on a call wins.\n\
Fail-open: an unknown mode name or variant is silently ignored and does not clobber existing sticky state.\n\
Excluded (own mode in their input schema): moot_reclassify_fdc, moot_palace_import, moot_vault_import, moot_lens_partial_cue.\n\
report_withheld — per-call global modifier; only true enables it (default off). For precise, shaped, vague, connected, distilled, federated and transcript recall, and partial-cue, keystones and trust-synthesis lenses, adds integer meta.withheldBySensitivity: primary candidates excluded only by LocusKit's default adjective-sensitivity ceiling while all other frame predicates admit. An explicit sensitivity filter yields zero. Keystones counts only ranked topK endpoint drawers rejected at hydration by that ceiling, not all graph endpoints. Later provenance projection and tunnel counts are separate. Rows and ordering are unchanged; the key is absent when off.\n\
chest_diversity — per-call global modifier; on or off (default: the estate preference chest_recall_diversity). On moot_memory_search, on treats two hits in one chest as one topic in the diversity rerank; off uses the shingle term alone. Any other value is ignored.\n\
start_date, end_date — per-call global modifiers; the event-time window. Each is an ISO-8601 date (YYYY-MM-DD, covering the whole UTC day) or instant; both bounds are inclusive and either may be given alone. Time is a filter, never a weight: on the row-returning operations (moot_memory_search, every moot_recall_* verb, moot_memory_recall_transcript, moot_memory_list, moot_fact_search, moot_fact_timeline, and the partial-cue, precedence, successors, moment, free-association and constellation lenses) a row whose event time falls outside the window is never a candidate; moment and precedence narrow their own window to the overlap. A malformed or inverted bound is an invalid_argument error on those operations. Writes, status, help, dreaming, reindex and the synthesis lenses ignore both.";
