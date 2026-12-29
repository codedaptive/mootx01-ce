// codechi:test zit
use serving_lib::{FirstPartyAuthProtocol as P, VersionCompatibilityVerdict as V};

use super::support::profile::mootx01_profile;

#[test]
fn constants_are_exact() {
    let strings = [
        (P::AUTHORIZATION_HEADER, "authorization"),
        (P::CONTENT_TYPE, "application/json"),
        (P::REQUEST_METHOD, "POST"),
        (P::AUTH_PROTOCOL_IDENTIFIER, "hmac-sha256-hkdf-v1"),
        (P::MCP_PROTOCOL_VERSION, "2025-11-25"),
    ];
    for (actual, expected) in strings {
        assert_eq!(actual, expected);
    }
    assert_eq!(P::DESCRIPTOR_SCHEMA_VERSION, 3);
    assert_eq!(P::CONTRACT_REVISION, 2);
    let counts = [
        (P::ROOT_KEY_BYTE_COUNT, 32),
        (P::NONCE_BYTE_COUNT, 32),
        (P::SESSION_IDENTIFIER_BYTE_COUNT, 16),
        (P::MAC_BYTE_COUNT, 32),
        (P::MAX_CHALLENGES, 128),
        (P::MAX_SESSIONS, 64),
        (P::HANDSHAKE_MAX_BODY_BYTES, 8192),
    ];
    for (actual, expected) in counts {
        assert_eq!(actual, expected);
    }
    let durations = [
        (P::REPLAY_WINDOW_WIDTH, 128),
        (P::CHALLENGE_LIFETIME, 30),
        (P::SESSION_IDLE_TIMEOUT, 900),
        (P::SESSION_ABSOLUTE_TIMEOUT, 28_800),
    ];
    for (actual, expected) in durations {
        assert_eq!(actual, expected);
    }
}

#[test]
fn profile_header_lookup_names() {
    let profile = mootx01_profile();
    assert_eq!(profile.sequence_header(), "mootx01-sequence");
    assert_eq!(profile.request_mac_header(), "mootx01-request-mac");
    assert_eq!(profile.response_mac_header(), "mootx01-response-mac");
}

#[test]
fn version_compatibility_verdict_wire_strings() {
    let rows = [
        (V::Compatible, "compatible"),
        (V::GenerationDowngrade, "generationDowngrade"),
        (V::KeepOwnerNoOverlap, "keepOwnerNoOverlap"),
        (V::CandidateCannotReadEstate, "candidateCannotReadEstate"),
        (V::LegacyNotEligibleForAutomatedTakeover, "legacyNotEligibleForAutomatedTakeover"),
        (V::UpdateApp, "updateApp"),
        (V::UpdateCliService, "updateCliService"),
        (V::UpdateCliClient, "updateCliClient"),
        (V::RepairOwnership, "repairOwnership"),
    ];
    assert_eq!(V::ALL_CASES.to_vec(), rows.iter().map(|(v, _)| *v).collect::<Vec<_>>());
    for (verdict, wire) in rows {
        assert_eq!(verdict.raw_value(), wire);
        assert_eq!(V::from_raw_value(wire), Some(verdict));
    }
    assert_eq!(V::from_raw_value("Compatible"), None);
}
