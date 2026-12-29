/// Usage text for the `help` command and parse failures.
pub fn usage() -> &'static str {
    "moot-mgr — MOOTx01 observer/manager (Rust)\n\
\n\
USAGE:\n\
\u{20}\u{20}moot-mgr <command>\n\
\n\
COMMANDS:\n\
\u{20}\u{20}monitoring on        Enable monitoring fleet-wide (broadcast to consumers)\n\
\u{20}\u{20}monitoring off       Disable monitoring fleet-wide\n\
\u{20}\u{20}monitoring status    Print the current monitoring state (ON/OFF)\n\
\u{20}\u{20}retention run        Run one retention pass now (roll off old samples)\n\
\u{20}\u{20}status               Print the full status surface\n\
\u{20}\u{20}serve                Run the resident host: loopback HTTP read-API +\n\
\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{20}gated UDS control channel + retention loop (blocks)\n\
\u{20}\u{20}help                 Print this message\n\
\n\
ENVIRONMENT:\n\
\u{20}\u{20}MOOT_MGR_RETENTION_SECONDS          Retention window in seconds (default 604800 = 7d)\n\
\u{20}\u{20}MOOT_MGR_RETENTION_CADENCE_SECONDS  Resident retention-loop cadence (default 3600 = 1h)\n\
\u{20}\u{20}MOOT_MGR_HTTP_PORT                  Loopback HTTP read-API port (serve; default 4200)\n\
\u{20}\u{20}MOOT_MGR_CONTROL_TOKEN              Bearer token gating HTTP control (serve; required, >=16 chars)\n\
\u{20}\u{20}MOOT_MGR_CONTROL_SOCKET             UDS path for the gated control channel (serve)\n\
\u{20}\u{20}MOOT_MGR_ESTATES_DIR                Admin-plane estates directory (serve)"
}
