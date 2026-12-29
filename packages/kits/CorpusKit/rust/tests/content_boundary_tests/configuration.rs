// codechi:test zit
use super::*;

// ── Operating-mode / index-unit validation ───────────────────────────────

#[cfg(feature = "standalone-passages")]
#[test]
fn attached_mode_rejects_passage_configuration_before_writing() {
    let result = CorpusContentConfiguration::new(
        CorpusOperatingMode::Attached,
        CorpusIndexUnitPolicy::TokenWindows {
            window_tokens: 512,
            overlap_tokens: 64,
        },
    );
    assert!(matches!(
        result,
        Err(CorpusKitError::AttachedModeViolation(_))
    ));
}

#[cfg(feature = "standalone-passages")]
#[test]
fn invalid_passage_windows_are_rejected() {
    let result = CorpusContentConfiguration::new(
        CorpusOperatingMode::Standalone,
        CorpusIndexUnitPolicy::TokenWindows {
            window_tokens: 0,
            overlap_tokens: 0,
        },
    );
    assert!(matches!(
        result,
        Err(CorpusKitError::InvalidConfiguration(_))
    ));
    let result = CorpusContentConfiguration::new(
        CorpusOperatingMode::Standalone,
        CorpusIndexUnitPolicy::TokenWindows {
            window_tokens: 512,
            overlap_tokens: 512,
        },
    );
    assert!(matches!(
        result,
        Err(CorpusKitError::InvalidConfiguration(_))
    ));
}

#[test]
fn valid_configurations_construct_and_gate_mutation() {
    let attached = CorpusContentConfiguration::new(
        CorpusOperatingMode::Attached,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .expect("attached whole-content is valid");
    assert!(!attached.allows_content_mutation());

    let standalone = CorpusContentConfiguration::new(
        CorpusOperatingMode::Standalone,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .expect("standalone whole-content is valid");
    assert!(standalone.allows_content_mutation());

    #[cfg(feature = "standalone-passages")]
    {
        let passages = CorpusContentConfiguration::new(
            CorpusOperatingMode::Standalone,
            CorpusIndexUnitPolicy::TokenWindows {
                window_tokens: 512,
                overlap_tokens: 64,
            },
        )
        .expect("standalone passages is valid");
        assert!(passages.allows_content_mutation());
    }
}
