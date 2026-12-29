/// Usage text shown for `--help`, no args, or a bad invocation.
func usageText() -> String {
    """
    moot-bridge — a bridging MCP memory server.

    USAGE:
      moot-bridge --config <c.json> [--stats-store <stats.sqlite>] [--report-interval N]

    The AI client launches this as its single memory MCP server. Each WRITE the
    primary's verbMap names is mirrored to the other configured backend (e.g.
    MemPalace AND mootx01) after the primary replies; every READ is served from
    whichever backend is currently PRIMARY. The AI flips the primary mid-session
    with the bridge_set_primary tool. bridge_status reports the current primary, a
    latency summary per series and the total count of secondary write failures.

    --stats-store <path>  emit per-backend latency series and the
                          secondary-failure count into the ObserverSink stats
                          store for moot-mgr.
    --report-interval N   seconds between stderr/stats-store flushes (default 30).

    """
}
