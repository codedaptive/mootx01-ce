use genius_locus_kit::EstatePostureMismatch;

/// Add no upgrade advice because the command running is already upgrade.
pub(super) fn posture_refusal_line(mismatch: &EstatePostureMismatch) -> String {
    format!("mootx01 upgrade: estate posture refused: {mismatch}")
}
