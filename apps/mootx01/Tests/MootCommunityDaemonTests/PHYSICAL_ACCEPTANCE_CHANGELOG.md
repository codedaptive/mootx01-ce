# PHYSICAL_ACCEPTANCE changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## 0.1.1 -- 2026-11-21

- 2026-11-20 — agent-ac4548b1bd1aa25db (no K or R id): the resident gate liveness exit writes its fatal line, last-exit report and marker-removal failures through a write that sets SIGPIPE off for its descriptor, so a closed stderr or stdout is dropped or throws instead of killing the process; the exit still removes its markers and exits 75. A subprocess test runs the contract host's gate-liveness probe with stderr closed and checks the report line, the removed marker and exit 75. The contract tests locate the contract host through one shared helper. The interface names the probe's marker variable, says a failed stderr write is logged to stderr only when stderr is open, and states the no-SIGPIPE rule.
