use super::describe_verb_dispatch_error;
use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatVersion, MigrationRequiredCause};
use genius_locus_kit::VerbDispatchError;

#[test]
fn describe_verb_dispatch_error_passes_estate_format_text_through() {
    let rows: [(&str, VerbDispatchError, &str); 3] = [
        (
            "storage failure",
            VerbDispatchError::EstateFormat(EstateFormatError::Storage("disk image unreadable".to_string())),
            "estate format storage failure: disk image unreadable",
        ),
        (
            "unstamped estate",
            VerbDispatchError::EstateFormat(EstateFormatError::MigrationRequired {
                current: EstateFormatVersion::CURRENT,
                cause: MigrationRequiredCause::Unstamped,
            }),
            "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped",
        ),
        (
            "unsupported format",
            VerbDispatchError::EstateFormat(EstateFormatError::Unsupported {
                found: EstateFormatVersion { major: 1, minor: 20 },
                current: EstateFormatVersion::V1_19,
            }),
            "estate format 1.20 is not directly supported by GLK 1.19",
        ),
    ];
    for (label, error, expected) in rows {
        assert_eq!(describe_verb_dispatch_error(&error), expected, "{label}");
    }
}
