use std::io;
use std::process::ExitCode;
use std::sync::Arc;

use aria_mcp::mootx01_serving_profile::mootx01_serving_profile;
use serving_lib::{
    proxy_wait_for_daemon, run_bridge, BridgeEnd, FrameReply, LineFrameSource, Logger,
};

use super::daemon_frame_port::DaemonFramePort;
use super::daemon_port::daemon_port;
use super::probe_read_timeout::PROBE_READ_TIMEOUT;
use super::proxy_logger::ProxyLogger;
use super::proxy_message::ProxyMessage;
use super::wait_endpoint::wait_endpoint;
use super::writer_frame_sink::WriterFrameSink;
use crate::core::daemon_client;
use crate::exit;

pub fn run(daemon_url: Option<String>) -> ExitCode {
    let logger: Arc<dyn Logger> = Arc::new(ProxyLogger::new(io::stderr()));
    let port = match daemon_port(daemon_url.as_deref(), daemon_client::resolved_port) {
        Ok(port) => port,
        Err(refused) => {
            logger.log(&refused.to_string());
            return ExitCode::from(exit::FAILURE);
        }
    };
    let profile = mootx01_serving_profile();
    let up = proxy_wait_for_daemon(
        &wait_endpoint(daemon_url, port),
        &mut |_, body| {
            daemon_client::post_frame_within(port, body, PROBE_READ_TIMEOUT)
                .map(|(status, body)| FrameReply { status: Some(status), body })
                .map_err(|e| e.to_string())
        },
        &mut |d| {
            std::thread::sleep(d);
            Ok(())
        },
        logger.as_ref(),
        &profile,
    );
    if !up {
        return ExitCode::from(exit::FAILURE);
    }
    logger.log(&ProxyMessage::Bridging(port).to_string());

    let end = run_bridge(
        &mut LineFrameSource::new(io::stdin()),
        Arc::new(DaemonFramePort { port, logger: Arc::clone(&logger) }),
        Arc::new(WriterFrameSink::new(io::stdout(), Arc::clone(&logger))),
        logger.as_ref(),
        &profile,
    );
    match end {
        BridgeEnd::ReadError(error) => {
            logger.log(&ProxyMessage::StdinReadError(error).to_string());
            ExitCode::from(exit::FAILURE)
        }
        BridgeEnd::EndOfInput => {
            logger.log(&ProxyMessage::StdinClosed.to_string());
            ExitCode::from(exit::OK)
        }
    }
}
