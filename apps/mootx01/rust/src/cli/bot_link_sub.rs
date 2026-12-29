//! `BotLinkSub`: the `mootx01 botlink` subcommand selector.

/// `mootx01 botlink` subcommand selector.
#[derive(Debug, Clone, PartialEq)]
pub enum BotLinkSub {
    /// `botlink ping` — liveness + identity: moot_estate_ping + transport attribution.
    Ping,
    /// `botlink list` — emit the MCP tools/list result object; cursors followed internally.
    List,
    /// `botlink call <verb>` — one ARIA tool call; stdout is the raw MCP result object.
    Call {
        verb: String,
        /// `--args <json>` base object (optional).
        args_json: Option<String>,
        /// All remaining tokens (captured verbatim for KV parsing in the engine).
        kv: Vec<String>,
    },
    /// `botlink rpc [frame]` — forward one raw JSON-RPC frame and print the response.
    Rpc {
        /// The frame as a positional argument; None = read from stdin to EOF.
        frame: Option<String>,
    },
}
