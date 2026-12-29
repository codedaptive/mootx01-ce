use genius_locus_kit::EstateOpenPosture;

/// Report a registered estate created plaintext because its manifest declares
/// that posture. `main` supplies the manifest path and a stderr sink only for
/// registered SQLite opens. Pending encryption is reported separately.
pub(crate) fn report_plaintext_creation(
    posture: &EstateOpenPosture,
    manifest_path: &std::path::Path,
    mut warn: impl FnMut(&str),
) {
    use genius_locus_kit::estate_open_posture::EstateOpenPostureKind;

    if posture.kind == EstateOpenPostureKind::NewPlaintextDeclared {
        warn(&format!(
            "ARIA_MCP: creating estate UNENCRYPTED — its manifest {} declares plaintext. Run `mootx01 upgrade` to encrypt.",
            manifest_path.display()
        ));
    }
}

#[cfg(test)]
#[path = "report_plaintext_creation/report_plaintext_creation_tests.rs"]
mod plaintext_creation_tests;
