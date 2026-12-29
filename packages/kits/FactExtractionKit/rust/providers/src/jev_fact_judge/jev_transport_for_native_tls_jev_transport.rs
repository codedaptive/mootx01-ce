use super::io_failure::io_failure;
use super::step_timeout::step_timeout;
use super::{
    jev_request_bytes, read_http_response, JevDeadlineStream, JevHttpResponse, JevJudgeFailure, JevTransport,
    NativeTlsJevTransport, JEV_HOST, JEV_TOTAL_TIMEOUT,
};
use std::io::Write;
use std::net::TcpStream;

impl JevTransport for NativeTlsJevTransport {
    fn post(&self, body: &[u8], bearer: &str) -> Result<JevHttpResponse, JevJudgeFailure> {
        let deadline = std::time::Instant::now() + JEV_TOTAL_TIMEOUT;
        let mut last = JevJudgeFailure::Offline;
        let mut connected = None;
        for address in Self::resolve()? {
            match TcpStream::connect_timeout(&address, step_timeout(deadline)?) {
                Ok(tcp) => { connected = Some(tcp); break; }
                Err(error) => last = io_failure(error),
            }
        }
        let tcp = connected.ok_or(last)?;
        // Every read and write from here on, the TLS handshake included, is
        // bounded by the whole request's deadline.
        let connector = native_tls::TlsConnector::new().map_err(|_| JevJudgeFailure::Transport("tls setup".into()))?;
        let mut stream = connector.connect(JEV_HOST, JevDeadlineStream::new(tcp, deadline)).map_err(|error| {
            if std::time::Instant::now() >= deadline { return JevJudgeFailure::Timeout; }
            match error {
                native_tls::HandshakeError::Failure(_) => JevJudgeFailure::Transport("tls handshake".into()),
                native_tls::HandshakeError::WouldBlock(_) => JevJudgeFailure::Timeout,
            }
        })?;
        stream.write_all(&jev_request_bytes(body, bearer)).map_err(io_failure)?;
        stream.flush().map_err(io_failure)?;
        read_http_response(&mut stream)
    }
}
