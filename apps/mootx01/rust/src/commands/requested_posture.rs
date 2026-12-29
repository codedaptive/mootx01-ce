use genius_locus_kit::EstatePostureMismatch;

pub(crate) fn refusal_line(command: &str, mismatch: &EstatePostureMismatch) -> String {
    let mut line = format!("mootx01 {command}: estate posture refused: {mismatch}");
    if *mismatch == EstatePostureMismatch::PlaintextRequestedOnNonPlaintextFile {
        line.push_str(" If the estate is encrypted, run `mootx01 upgrade` to record its encrypted posture.");
    }
    line
}

#[cfg(test)]
#[path = "requested_posture_tests.rs"]
mod tests;
