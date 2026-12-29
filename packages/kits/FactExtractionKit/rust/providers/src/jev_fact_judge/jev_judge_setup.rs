use super::{JevClock, JevFailureLog, JevKeySource, JevTransport};
use std::sync::Arc;

/// What the host needs to wrap a local judge in the Jev judge: the key source,
/// the transport (the product's `NativeTlsJevTransport`; tests a stub), the
/// failure log and the clock. Its `Debug` shows no key.
#[derive(Clone)]
pub struct JevJudgeSetup {
    pub key_source: JevKeySource,
    pub transport: Arc<dyn JevTransport>,
    pub failure_log: Option<JevFailureLog>,
    pub clock: JevClock,
}

impl std::fmt::Debug for JevJudgeSetup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("JevJudgeSetup { key: <redacted> }") }
}
