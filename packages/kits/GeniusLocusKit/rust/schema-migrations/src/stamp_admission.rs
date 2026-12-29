use genius_locus_kit::estate_format::EstateFormatVersion;

/// What `admit_stamp` admits an estate's format stamp as: the current format,
/// which needs no capsule, or a historical format the compiled chain migrates
/// from `found`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StampAdmission {
    Current,
    Historical { found: EstateFormatVersion },
}
