// codechi:test zut
use super::manager_lane_error::ManagerLaneError;

#[test]
fn error_codes_and_credential_retention() {
    use ManagerLaneError::*;
    for (error, code, drops) in [
        (LaneNotRunning, "lane_not_running", false),
        (Unreachable, "lane_unreachable", false),
        (PasswordTooShort, "password_too_short", false),
        (PasswordNotSet, "password_not_set", true),
        (PasswordWrong, "unauthorized", true),
        (SetupRefused, "setup_refused", false),
        (Throttled { retry_after_seconds: Some(30) }, "throttled", false),
        (Busy { retry_after_seconds: Some(1) }, "busy", false),
        (Unavailable, "unavailable", false),
        (Refused { status: 401, code: Some("token_invalid".into()) }, "token_invalid", false),
        (Refused { status: 403, code: None }, "refused", false),
        (BadResponse, "bad_response", false),
        (WeakVerifier, "weak_verifier", false),
        (DaemonNotVerified, "daemon_not_verified", false),
        (CredentialStale, "credential_stale", true),
    ] {
        assert_eq!(error.code(), code);
        assert_eq!(error.drops_credential(), drops, "{error:?}");
    }
}
