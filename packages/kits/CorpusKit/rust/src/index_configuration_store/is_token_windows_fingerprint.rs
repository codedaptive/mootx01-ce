// is_token_windows_fingerprint.rs: `is_token_windows_fingerprint`, which reads the policy kind back from a bound fingerprint.

use super::passage_policy_constants::TOKEN_WINDOWS_FINGERPRINT_PREFIX;

/// Whether `fingerprint`, as persisted, was written by the token-windows policy.
pub fn is_token_windows_fingerprint(fingerprint: &str) -> bool {
    fingerprint.starts_with(TOKEN_WINDOWS_FINGERPRINT_PREFIX)
}

#[cfg(all(test, feature = "standalone-passages"))]
mod tests {
    use super::is_token_windows_fingerprint;
    use crate::index_configuration_store::policy_fingerprint;
    use crate::schema_profile::CorpusIndexUnitPolicy;

    #[test]
    fn is_token_windows_fingerprint_reads_the_policy_kind() {
        let written = policy_fingerprint(CorpusIndexUnitPolicy::TokenWindows {
            window_tokens: 256,
            overlap_tokens: 32,
        });
        for (fingerprint, expected) in [
            ("token-windows-v1:corpus-alphanumeric-v1:512:64", true),
            (written.as_str(), true),
            ("whole-content-v1", false),
            ("whole-content-v1:token-windows", false),
            ("", false),
        ] {
            assert_eq!(is_token_windows_fingerprint(fingerprint), expected, "{fingerprint:?}");
        }
    }
}
