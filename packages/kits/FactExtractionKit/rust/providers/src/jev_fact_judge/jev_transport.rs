use super::{JevHttpResponse, JevJudgeFailure};

/// Sends one Jev request: `body` as the POST body to the fixed TypeSafe
/// endpoint with `bearer` as the bearer token, one request per connection.
/// The product's is `NativeTlsJevTransport`; tests use a stub. Swift twin: the
/// `JevTransport` protocol.
pub trait JevTransport: Send + Sync {
    /// The response to one POST.
    fn post(&self, body: &[u8], bearer: &str) -> Result<JevHttpResponse, JevJudgeFailure>;
}
