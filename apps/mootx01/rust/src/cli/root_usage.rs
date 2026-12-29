//! `root_usage`: the root usage text.

/// Root usage text. Abstracts per spec §4; one line per subcommand.
pub fn root_usage() -> &'static str {
    "OVERVIEW: ARIA MCP server and estate management tool.\n\
     \n\
     USAGE: mootx01 <subcommand>\n\
     \n\
     OPTIONS:\n\
     \x20 --version               Print the version and exit.\n\
     \x20 -h, --help              Show help information.\n\
     \n\
     SUBCOMMANDS:\n\
     \x20 serve                   Start the ARIA MCP server (stdio, or resident HTTP when --http / MOOTX01_HTTP_PORT is set).\n\
     \x20 install                 Wire mootx01 into MCP clients.\n\
     \x20 uninstall               Remove mootx01 from MCP clients.\n\
     \x20 db                      Manage estate databases.\n\
     \x20 preference              List or set an estate's on/off preferences (fact extraction, consolidation, ...).\n\
     \x20 facts                   Read or set estate-wide settings for extracted facts (the confidence floor).\n\
     \x20 recall-effort           Read or set the server's recall effort (low, medium, high, ultra).\n\
     \x20 candidate-pick          Read or set how the server's re-ranker picks its candidates (score, legacy).\n\
     \x20 jev-judge               Read or set the optional cloud fact judge (Jev): on or off, and its TypeSafe API key.\n\
     \x20 models                  Install the fact-extraction model packages a models manifest names.\n\
     \x20 status                  Show server state, active estate, and wired clients.\n\
     \x20 query                   Issue a single ARIA tool call (v1.0: MCP subprocess passthrough).\n\
     \x20 botlink                 One-shot MCP transport for cloud agents (machine JSON stdout, loopback only).\n\
     \x20 proxy                   Proxy stdin JSON-RPC frames to the resident daemon over loopback HTTP (for Claude Desktop).\n\
     \x20 upgrade                 Upgrade mootx01 to the latest release or a local build.\n\
     \x20 unlock                  Authenticate and issue a sensitivity-tier grant (private → midnight; secret → 30 min).\n\
     \x20 lock                    Revoke all sensitivity grants immediately.\n\
     \x20 manager-lane            Open a manager lane setup window; its code is shown on this terminal only.\n\
     \x20 enable                  Enable an optional feature (memory-tool, harness-memory).\n\
     \x20 disable                 Disable an optional feature (memory-tool, harness-memory).\n\
     \n\
     \x20 See 'mootx01 help <subcommand>' for detailed help."
}
