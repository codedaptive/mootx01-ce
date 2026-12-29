// codechi:test rit
use moot_product_identity::{keychain, services};

use super::mootx01_serving_profile::mootx01_serving_profile;

#[test]
fn mootx01_serving_profile_spells_every_value() {
    let p = mootx01_serving_profile();
    for (field, actual, expected) in [
        ("descriptor_domain", &p.descriptor_domain, "MOOTX01-DESCRIPTOR-v1"),
        ("session_domain", &p.session_domain, "MOOTX01-DAEMON-SESSION-v1"),
        ("auth_domain", &p.auth_domain, "MOOTX01-AUTH-v1"),
        ("server_proof_domain", &p.server_proof_domain, "MOOTX01-SERVER-PROOF-v1"),
        ("client_proof_domain", &p.client_proof_domain, "MOOTX01-CLIENT-PROOF-v1"),
        ("session_key_domain", &p.session_key_domain, "MOOTX01-REQUEST-SESSION-v1"),
        ("established_domain", &p.established_domain, "MOOTX01-ESTABLISHED-v1"),
        ("request_domain", &p.request_domain, "MOOTX01-REQUEST-v1"),
        ("response_domain", &p.response_domain, "MOOTX01-RESPONSE-v1"),
        ("authorization_scheme", &p.authorization_scheme, "Mootx01Session"),
        ("sequence_header_wire_name", &p.sequence_header_wire_name, "Mootx01-Sequence"),
        ("request_mac_header_wire_name", &p.request_mac_header_wire_name, "Mootx01-Request-MAC"),
        ("response_mac_header_wire_name", &p.response_mac_header_wire_name, "Mootx01-Response-MAC"),
        ("keychain_service", &p.keychain_service, keychain::DAEMON_AUTH_SERVICE),
        ("keychain_account", &p.keychain_account, "installation-root-v1"),
        ("auth_key_identifier", &p.auth_key_identifier, "installation-root-v1"),
        ("provider_identifier", &p.provider_identifier, services::MANAGER_LABEL),
        ("service_identifier", &p.service_identifier, services::DAEMON_LABEL),
        ("endpoint", &p.endpoint, "http://127.0.0.1:4242/mcp/first-party"),
        ("request_path", &p.request_path, "/mcp/first-party"),
        ("challenge_path", &p.challenge_path, "/mcp/first-party/session/challenge"),
        ("establish_path", &p.establish_path, "/mcp/first-party/session/establish"),
        (
            "restrict_recall_to_exportable_method",
            &p.restrict_recall_to_exportable_method,
            "mootx01/session/restrict-recall-to-exportable",
        ),
        ("hosted_estates_method", &p.hosted_estates_method, "mootx01/host/hosted-estates"),
        (
            "open_manager_setup_window_method",
            &p.open_manager_setup_window_method,
            "mootx01/manager/open-setup-window",
        ),
        ("product_name", &p.product_name, "mootx01"),
        ("daemon_start_command", &p.daemon_start_command, "mootx01 serve --http 4242"),
    ] {
        assert_eq!(actual, expected, "{field}");
    }
}
