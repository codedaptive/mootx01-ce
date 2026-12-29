// GroundedSynthesis recipe tests, one file per subject under `tests/`. The
// shared estate fixtures live in `../support.rs`.

// GS-1, 2, 4, 6, 7: recall, synthesis and the pool cap.
mod recall_and_cap;
// GS-3: the capability gate.
mod capability_gate;
// GS-5: the scoring-evidence gate on a degraded estate.
mod scoring_evidence_gate;
// GS-6b and the provenance encoding: the provenance gate.
mod provenance_gate;
