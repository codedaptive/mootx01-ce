// codechi:test rit
//! Unit tests for `glk_error_reason`, through the detail an `AdminError::EngineFailure` renders.

use super::glk_error_reason;
use super::AdminError;
use genius_locus_kit::GeniusLocusKitError;

#[test]
fn engine_failure_detail_renders_glk_error_as_swift_description() {
    let estate_uuid = uuid::Uuid::parse_str("E621E1F8-C36C-495A-93FC-0C247A3E6E5F")
        .expect("valid uuid")
        .into_bytes();
    let rows = [
        (
            GeniusLocusKitError::EstateNotOpen { estate_uuid },
            "estate operation failed: estate E621E1F8-C36C-495A-93FC-0C247A3E6E5F is not \
             open in this kit",
        ),
        (
            GeniusLocusKitError::IdentityFolderRequired,
            "estate operation failed: IdentityFolderRequired",
        ),
    ];
    for (error, expected) in rows {
        let detail = AdminError::EngineFailure { reason: glk_error_reason(&error) }.detail();
        assert_eq!(detail, expected, "{error:?}");
    }
}
