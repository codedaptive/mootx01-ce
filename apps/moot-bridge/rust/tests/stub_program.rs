use std::path::Path;

pub(crate) const LOG_ENV_VAR: &str = "MOOT_BRIDGE_STUB_LOG";

pub(crate) const STUB_PROGRAM: &str = r#"
# Stub MCP backend for the moot-bridge frame-rejection tests.
#
# Appends every line received to $MOOT_BRIDGE_STUB_LOG so a test can assert what
# did and did not reach the backend, then replies the way a real JSON-RPC server
# replies:
#   line with a numeric "id"      -> a result echoing that id
#   line with "method" and no id  -> a notification: no reply
#   anything else                 -> parseError with a null id. This is the unread
#     response that desynchronizes a session when a frame that should have been
#     refused gets through, so the stub must produce it.
{
    log_path = ENVIRON["MOOT_BRIDGE_STUB_LOG"]
    print $0 >> log_path
    fflush(log_path)
    if (match($0, /"id"[ ]*:[ ]*[0-9]+/)) {
        id_text = substr($0, RSTART, RLENGTH)
        sub(/^"id"[ ]*:[ ]*/, "", id_text)
        printf "{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{\"tools\":[],\"echo\":%s}}\n", id_text, id_text
    } else if (index($0, "\"method\"") > 0) {
        # a notification — a real backend sends nothing back
    } else {
        printf "{\"jsonrpc\":\"2.0\",\"id\":null,\"error\":{\"code\":-32700,\"message\":\"stub backend: parse error\"}}\n"
    }
    fflush()
}
"#;

pub(crate) fn logging_awk_command(log: &Path, script: &Path) -> String {
    format!(
        "{}=\"{}\" /usr/bin/awk -f \"{}\"",
        LOG_ENV_VAR,
        log.display(),
        script.display()
    )
}
