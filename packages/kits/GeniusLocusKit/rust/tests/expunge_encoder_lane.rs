// expunge_encoder_lane.rs
//
// The encoder span lane is part of the expunge destruction contract
// (GENIUSLOCUSKIT_SPEC §B-2a step 2, §B-2b step 3a). The span-encode duty
// stores up to max_spans int8 span vectors per drawer under the ENCODER's
// model id (`<model>-w<window>`), which is neither the distillation lane nor
// the corpus model id. Expunge and the integrity sweep must delete those rows
// for the erased drawer and leave every other drawer's rows alone.
//
// Tests (twin of Swift `ExpungeEncoderLaneTests`):
//   L1 — expunge scrubs the span rows under an `encoder_models` registry id
//        (no encoder registered for the session).
//   L2 — expunge scrubs the span rows under the session's registered encoder
//        when the registry holds no row for it.
//   L3 — the integrity sweep scrubs the span rows of a crash-window row.
//
// Every test also pins the scope: a sibling drawer's span rows under the
// same model id survive the erase byte-identical.

mod registered_encoder;
mod registry_lane;
mod support;
mod sweep;
