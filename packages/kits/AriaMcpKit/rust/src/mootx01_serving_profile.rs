use moot_product_identity::{keychain, services};
use serving_lib::ServingProfile;

pub fn mootx01_serving_profile() -> ServingProfile {
    ServingProfile {
        descriptor_domain: "MOOTX01-DESCRIPTOR-v1".into(),
        session_domain: "MOOTX01-DAEMON-SESSION-v1".into(),
        auth_domain: "MOOTX01-AUTH-v1".into(),
        server_proof_domain: "MOOTX01-SERVER-PROOF-v1".into(),
        client_proof_domain: "MOOTX01-CLIENT-PROOF-v1".into(),
        session_key_domain: "MOOTX01-REQUEST-SESSION-v1".into(),
        established_domain: "MOOTX01-ESTABLISHED-v1".into(),
        request_domain: "MOOTX01-REQUEST-v1".into(),
        response_domain: "MOOTX01-RESPONSE-v1".into(),
        authorization_scheme: "Mootx01Session".into(),
        sequence_header_wire_name: "Mootx01-Sequence".into(),
        request_mac_header_wire_name: "Mootx01-Request-MAC".into(),
        response_mac_header_wire_name: "Mootx01-Response-MAC".into(),
        keychain_service: keychain::DAEMON_AUTH_SERVICE.into(),
        keychain_account: "installation-root-v1".into(),
        auth_key_identifier: "installation-root-v1".into(),
        provider_identifier: services::MANAGER_LABEL.into(),
        service_identifier: services::DAEMON_LABEL.into(),
        endpoint: "http://127.0.0.1:4242/mcp/first-party".into(),
        request_path: "/mcp/first-party".into(),
        challenge_path: "/mcp/first-party/session/challenge".into(),
        establish_path: "/mcp/first-party/session/establish".into(),
        restrict_recall_to_exportable_method: "mootx01/session/restrict-recall-to-exportable".into(),
        hosted_estates_method: "mootx01/host/hosted-estates".into(),
        open_manager_setup_window_method: "mootx01/manager/open-setup-window".into(),
        product_name: "mootx01".into(),
        daemon_start_command: "mootx01 serve --http 4242".into(),
    }
}
