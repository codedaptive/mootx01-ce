use serving_lib::ServingProfile;

use super::bridge_fakes::RecordingLogger;
use crate::first_party::support::profile::mootx01_profile;

pub const REQUEST: &[u8] = br#"{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{}}"#;
pub const NULL_ID: &[u8] = br#"{"jsonrpc":"2.0","id":null,"method":"tools/call","params":{}}"#;
pub const VALID_BODY: &[u8] = br#"{"jsonrpc":"2.0","id":42,"result":{}}"#;

pub fn probe_profile() -> ServingProfile {
    ServingProfile {
        product_name: "probe".into(),
        daemon_start_command: "probe serve --http 4242".into(),
        ..mootx01_profile()
    }
}

impl RecordingLogger {
    pub fn lines(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}
