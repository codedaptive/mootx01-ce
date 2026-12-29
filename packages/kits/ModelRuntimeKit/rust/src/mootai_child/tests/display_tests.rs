// codechi:test zut
//! What each failure of the child prints. Swift twin: `MootAIFailure.description`.
use super::super::MootAIFailure;

/// The child's own failures and its error answers print their message alone;
/// a start refused past the reap deadline names the pid and the seconds waited.
#[test]
fn a_failure_prints_its_message() {
    for (failure, expected) in [
        (MootAIFailure::Unavailable("mootai executable is unavailable".into()), "mootai executable is unavailable"),
        (MootAIFailure::InferenceFailed("mootai child died twice on one request: pipe ended".into()),
            "mootai child died twice on one request: pipe ended"),
        (MootAIFailure::MalformedResponse("mootai answered out of protocol: x".into()), "mootai answered out of protocol: x"),
        (MootAIFailure::TimedOut("mootai request deadline exceeded".into()), "mootai request deadline exceeded"),
        (MootAIFailure::Answered { code: Some("waiting".into()), message: "the Neural Engine refused p".into() },
            "the Neural Engine refused p"),
        (MootAIFailure::PreviousChildNotExited { process_id: 42, waited_seconds: 5.0 },
            "mootai: the previous child 42 has not exited 5.0 s after its kill"),
    ] {
        assert_eq!(failure.to_string(), expected, "{failure:?}");
    }
}
