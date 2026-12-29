//! `subcommand_usage`: per-subcommand help text. One function of 333 lines, kept
//! whole under this conversion's no-logic-change rule.

/// Per-subcommand help text. Flag help strings per spec §4.
pub fn subcommand_usage(cmd: &str) -> String {
    match cmd {
        "serve" => "Start the ARIA MCP server (stdio, or resident HTTP when --http / MOOTX01_HTTP_PORT is set).\n\
            \n\
            USAGE: mootx01 serve [--db <name>|<dir>/<name>] [--http <port|auto>] [--frozen] [--in-memory] [--mount <name>]...\n\
            \n\
            OPTIONS:\n\
            \x20 --db <name>|<dir>/<name>  A registered estate by name, or a transient estate at <dir>/<name>/ (plaintext, no identity, forgotten at exit). Default: the active estate.\n\
            \x20 --in-memory             Serve from the in-memory backend: same protocol and algorithms, no filesystem; the estate lives and dies with this process.\n\
            \x20 --http <port|auto>      Resident HTTP port on 127.0.0.1 (also MOOTX01_HTTP_PORT). 'auto' hunts upward from 4242 to the first free port; an explicit port is exact. When set, runs the resident daemon (HTTP + autonomic governor + telemetry) instead of stdio.\n\
            \x20 --mount <name>          Also serve a registered estate beside the served one, with its own host (repeatable). Needs --http; refused with --frozen. Estates recorded by `db mount` are served too when the served estate is the active one and --in-memory is absent.\n\
            \x20 --frozen                Serve the estate as a read-only snapshot (also MOOTX01_FROZEN=1): no background workers, no recall traces or reward marks, mutating tools refused. stdio only — refused with --http.".into(),
        "install" => "Wire mootx01 into MCP clients.\n\
            \n\
            USAGE: mootx01 install [--target <ids>] [--location <scope>] [--mode <depth>] [--yes] [--grant-permissions] [--no-permissions] [--no-mgr] [--no-daemon] [--vault-on | --vault-off] [--reuse-db | --replace-db] [--no-encrypt]\n\
            \n\
            OPTIONS:\n\
            \x20 --target <ids>          Comma-separated client ids to install (e.g. claude,cursor). Default: interactive picker.\n\
            \x20 --location <scope>      Config scope: 'global' (default) or 'local' (project .mcp.json for Claude Code).\n\
            \x20 --mode <depth>          Integration depth for every selected client: 'server' (MCP only), 'skills' (server + mootx01-memory skill), or 'plugin' (server + native plugin). Default: prompt when interactive, else 'plugin'. Plugin falls back to skills on hosts without a plugin format.\n\
            \x20 -y, --yes               Skip prompts; auto-detect and install all present clients.\n\
            \x20 --grant-permissions     Write EVERY tool to permissions.allow (full auto-approval). Default is tiered: reads, additive writes and memory edits allow, other changes to existing state ask, destructive deny.\n\
            \x20 --no-permissions        Do not write tool permissions at all (skips the tiered default).\n\
            \x20 --no-mgr                Skip registering the moot-mgr management console as a background service.\n\
            \x20 --no-daemon             Wire clients directly to `mootx01 serve` over stdio and skip registering the resident HTTP daemon. Stop an existing resident for socket-free MCP operation.\n\
            \x20 --vault-on              Enable Vault MCP tools (moot_vault_*). Default behavior: vault is on when neither flag is specified.\n\
            \x20 --vault-off             Hide Vault MCP tools from the MCP surface. Disables import/export for a more secure install position.\n\
            \x20 --reuse-db              When an estate database already exists: adopt it as the default estate and reset the moot-mgr history store (no prompt).\n\
            \x20 --replace-db            When an estate database already exists: move it and the moot-mgr history to the platform trash so a fresh database is created on first serve. Asks for a typed confirmation unless --yes.\n\
            \x20 --no-encrypt            Create the default estate WITHOUT at-rest encryption (records a marker honored on first create; an existing estate is never re-postured). Default is encrypted. Run `mootx01 upgrade` at any time to encrypt an unencrypted estate.".into(),
        "uninstall" => "Remove mootx01 from MCP clients.\n\
            \n\
            USAGE: mootx01 uninstall [--target <ids>] [--location <scope>] [--yes] [--purge]\n\
            \n\
            OPTIONS:\n\
            \x20 --target <ids>          Comma-separated client ids to uninstall. Default: all wired.\n\
            \x20 --location <scope>      Config scope: 'global', 'local', or omitted for both. Local removes Claude Code project .mcp.json and .claude/settings.json.\n\
            \x20 -y, --yes               Skip prompts; uninstall from all wired clients.\n\
            \x20 --purge                 Also remove all estate databases and the moot-mgr history (moved to the platform trash after a typed confirmation; --yes skips the prompt). Full uninstall only.".into(),
        "db" => "Manage estate databases.\n\
            \n\
            USAGE: mootx01 db <create|register|unregister|list|open|mount|unmount|delete|set-password>\n\
            \n\
            A bare <name> means the default database location under the configuration directory; <dir>/<name> means exactly that place.\n\
            \n\
            SUBCOMMANDS:\n\
            \x20 create <name> [--no-encrypt] [--no-sensitive-tiers]\n\
            \x20                                     Create an estate at the default location and register it. --no-encrypt creates it WITHOUT at-rest encryption (default is encrypted); run `mootx01 upgrade` at any time to encrypt it later. --no-sensitive-tiers skips the tier-password prompts (see TIER PASSWORDS).\n\
            \x20 create <dir>/<name> --no-encrypt    Create an unregistered (plaintext) estate at that place; attach it with `--db <dir>/<name>`.\n\
            \x20 register <name>|<dir>/<name>        Register an existing estate in the catalog. Its files are not touched.\n\
            \x20 unregister <name>                   Forget a registered estate. Its files are not touched.\n\
            \x20 list                                List the registered estates, active first.\n\
            \x20 open <name>                         Make a registered estate the active one (used by serve, drain, dream, query and status).\n\
            \x20 mount <name>                        Add a registered estate to the mounted list. A resident started after this serves it beside the active estate. Changes only the catalog.\n\
            \x20 unmount <name>                      Remove a registered estate from the mounted list. The active estate is always mounted. A running resident stops serving it at its next start.\n\
            \x20 delete <name> [-y]                  Delete a registered estate: its files and its record. Asks for the owner's secret-tier password first; -y skips only the typed confirmation, never the password. Cannot delete a mounted estate, the active estate or 'default' (use uninstall --purge).\n\
            \x20 set-password <restricted|secret>    Set or change this install's password for one sensitivity tier (asked twice; the current password first when one is set). The other tier is unchanged.\n\
            \n\
            TIER PASSWORDS (Linux/Windows):\n\
            The restricted and secret passwords belong to this install, not to one estate. `mootx01 unlock` opens a tier with its password, and `db delete` requires the secret one. `db create` on a terminal asks for any tier that has no password yet (entered twice); --no-sensitive-tiers skips that and leaves such tiers sealed. When stdin is not a terminal, create leaves them sealed and says so. A sealed tier stays sealed until `mootx01 db set-password restricted|secret`. A tier password is read only from the terminal, never from stdin: with no terminal, set-password, delete and unlock refuse.".into(),
        "recall-effort" => "Read or set the server's recall effort.\n\
            \n\
            USAGE: mootx01 recall-effort [LEVEL] [--db <name>|<dir>/<name>]\n\
            \n\
            The level sets how many candidates the cross-encoder re-ranker takes and scores and how deep the keyword lane reaches: low 50 / 30 and 64, medium 100 / 60 and 128, high 150 / 100 and 256, ultra 512 / 300 and 512. Unset means low. The setting is a row of the estate's preferences table; a running server reads it at its next start (the moot_recall_effort_set tool sets a running server).\n\
            \n\
            ARGUMENTS:\n\
            \x20 <LEVEL>                   low, medium, high or ultra. Without it, print the level in force.\n\
            \n\
            OPTIONS:\n\
            \x20 --db <name>|<dir>/<name>  Estate whose preferences table holds the setting: a registered name, or a pathname for a transient estate. Default: the active estate.".into(),
        "jev-judge" => "Read or set the optional cloud fact judge (Jev): on or off, and its TypeSafe API key.\n\
            \n\
            USAGE: mootx01 jev-judge [on|off] [--key-stdin] [--clear-key] [--allow-plaintext-key] [--db <name>|<dir>/<name>]\n\
            \n\
            When a key is set and the judge is on, the fact judge asks TypeSafe's jev-latest whether each extracted fact is true, sending the span text, the fact and the template's meaning, and keeps the fact when Jev's p(true) reaches its template group's cut. A source that is private, secret, not exportable or imported from a vault is never sent, and any failure (offline, timeout, rate limit, a bad answer) leaves the fact to the on-device judge. Off by default. The key is read from standard input with --key-stdin and is never shown; it is set only here, never through an MCP tool. On an estate that stores its preferences in clear (a plaintext estate, or PostgreSQL without row encryption) a key is refused unless --allow-plaintext-key is given (benchmark estates opt in). Turning the judge off or clearing the key stops it at once in a running server; turning it on takes effect when the server next builds its fact extractor (at its start, or when fact extraction is turned on).\n\
            \n\
            ARGUMENTS:\n\
            \x20 <on|off>                  Turn the judge on or off. Omit to print the setting (or to change only the key).\n\
            \n\
            OPTIONS:\n\
            \x20 --key-stdin               Read the TypeSafe API key from standard input (one line).\n\
            \x20 --clear-key               Remove the stored key.\n\
            \x20 --allow-plaintext-key     Store the key on an estate that keeps its preferences in clear.\n\
            \x20 --db <name>|<dir>/<name>  Estate whose preferences table holds the setting: a registered name, or a pathname for a transient estate. Default: the active estate.".into(),
        "candidate-pick" => "Read or set how the server's re-ranker picks its candidates.\n\
            \n\
            USAGE: mootx01 candidate-pick [PICK] [--db <name>|<dir>/<name>]\n\
            \n\
            score takes the candidates by their retrieval score; legacy by their best rank in any lane (the round robin). Unset means score. The setting is a row of the estate's preferences table; a running server reads it at its next start (the moot_recall_candidate_pick_set tool sets a running server).\n\
            \n\
            ARGUMENTS:\n\
            \x20 <PICK>                    score or legacy. Without it, print the pick in force.\n\
            \n\
            OPTIONS:\n\
            \x20 --db <name>|<dir>/<name>  Estate whose preferences table holds the setting: a registered name, or a pathname for a transient estate. Default: the active estate.".into(),
        "facts" => "Read or set estate-wide settings for extracted facts.\n\
            \n\
            USAGE: mootx01 facts floor [VALUE] [--db <name>|<dir>/<name>]\n\
            \n\
            Extracted facts whose confidence is below the floor are not stored and are never shown for review. Facts already stored are kept. An estate that has never set a floor reads 0.\n\
            \n\
            SUBCOMMANDS:\n\
            \x20 floor                               Print the fact confidence floor.\n\
            \x20 floor <VALUE>                       Set it to a number in [0, 1] and print the value read back.\n\
            \n\
            OPTIONS:\n\
            \x20 --db <name>|<dir>/<name>  Estate to act on: a registered name, or <dir>/<name> for a transient estate. Default: the active estate.".into(),
        "models" => "Install the fact-extraction model packages a models manifest names.\n\
            \n\
            USAGE: mootx01 models install <id>|--defaults [--manifest <path|url>] [--db <name>|<dir>/<name>]\n\
            \x20      mootx01 models ort-library <absolute-path>\n\
            \n\
            Each package is fetched, checked against the manifest's sha256 and per-file pins, validated as activation validates it, and placed at <settingsDir>/models/<id>/; then its fact_extraction key is written. A package already installed from the same tarball is left as it is. This port takes the onnx and candle packages (it installs each one its validation accepts) and skips the coreai ones. A running daemon keeps the package it loaded; restart it after replacing a package (a full mootx01 upgrade restarts it; --backfill-only and a transient estate do not).\n\
            \n\
            SUBCOMMANDS:\n\
            \x20 install <id>                        Install one package.\n\
            \x20 install --defaults                  Install every package the manifest marks default.\n\
            \x20 ort-library <absolute-path>         Set recall_compression.ort_library in the configuration directory's settings to the path, unless an ort_library is already set there or in a profile. Exits 0 when written or kept, 1 when the path is not an existing regular file or the write fails, 64 on usage.\n\
            \n\
            OPTIONS:\n\
            \x20 --manifest <path|url>     The models manifest: a path, or a file or https URL. Default: models.json in the installed share (<install dir>/../share/mootx01).\n\
            \x20 --db <name>|<dir>/<name>  Estate whose settings receive the packages: the configuration directory for a registered estate, the estate's own directory for a transient one. Default: the active estate.".into(),
        "preference" => "List or set an estate preference.\n\
            \n\
            USAGE: mootx01 preference <list|get|set> [--db <name>|<dir>/<name>]\n\
            \n\
            Values: on, off for the switches; fact-extraction takes on or off and reads off until set; fact_extractor takes nuextract or apple; fact_extraction.judge takes on or off, fact_extraction.threshold_mode bins or curves, fact_extraction.receipt_bypass on or off and fact_extraction.extractor_unit gpu or neural_engine; fact_extraction.level.<kind> takes 95, 90, 85, 80 or 75 for one fact kind (a finder template). A key that has never been set reads as its default (on; off for chest_contradiction_candidates and chest_recall_diversity; nuextract for fact_extractor; `default` for the two fact_extraction stage rows, which then follow the installed package; `default` for fact_extraction.receipt_bypass, which is then off; `default` for fact_extraction.extractor_unit, which is then gpu; 90 for a quality level). A switch takes effect without a daemon restart; the fact_extraction rows take effect when the server next builds its fact extractor.\n\
            Keys: fact-extraction, fact_extraction, consolidation, contradiction_sweep, cross_encoder_routing, maintenance, adaptive_recall, fact_extractor, chest_contradiction_candidates, chest_recall_diversity, fact_extraction.judge, fact_extraction.threshold_mode, fact_extraction.receipt_bypass, fact_extraction.extractor_unit, fact_extraction.level.<kind>.\n\
            \n\
            SUBCOMMANDS:\n\
            \x20 list                                Print every preference key with its current value.\n\
            \x20 get <key>                           Print one preference's current value.\n\
            \x20 set <key> <value>                   Set one preference and print the value read back.\n\
            \n\
            OPTIONS:\n\
            \x20 --db <name>|<dir>/<name>  Estate to act on: a registered name, or <dir>/<name> for a transient estate. Default: the active estate.".into(),
        "status" => "Show server state, active estate, and wired clients.\n\
            \n\
            USAGE: mootx01 status".into(),
        "query" => "Issue a single ARIA tool call (v1.0: MCP subprocess passthrough).\n\
            \n\
            USAGE: mootx01 query <verb> [--db <name>|<dir>/<name>] [--json] [<args>...]\n\
            \n\
            ARGUMENTS:\n\
            \x20 <verb>                  ARIA verb name without moot_ prefix, e.g. 'drawer_recall'.\n\
            \x20 <args>                  Tool arguments as --key value pairs.\n\
            \n\
            OPTIONS:\n\
            \x20 --db <name>|<dir>/<name>  Estate to query: a registered name, or <dir>/<name> for a transient estate (forces the subprocess path). Default: the active estate.\n\
            \x20 --json                  Output raw JSON instead of human-readable text.\n\
            \n\
            If you are a cloud agent that cannot reach `127.0.0.1` on the user's\n\
            machine and MCP `moot_*` tools are absent, use `mootx01-botLink` on the\n\
            user's computer. Do not use `mootx01 query`. Do not open a remote MCP\n\
            URL. If `moot_*` MCP tools exist (Cursor on the Mac), use those and\n\
            stop.".into(),
        "botlink" => "One-shot MCP transport for cloud agents (machine JSON stdout, loopback only).\n\
            \n\
            USAGE: mootx01 botlink <ping|list|call|rpc> [--http <url>] [--db <name>]\n\
            \n\
            SUBCOMMANDS:\n\
            \x20 ping                    Liveness + identity: moot_estate_ping plus transport attribution.\n\
            \x20 list                    Emit the MCP tools/list result object; cursors are followed internally.\n\
            \x20 call                    Issue one ARIA tool call; stdout is the raw MCP result object.\n\
            \x20 rpc                     Forward one raw JSON-RPC frame (argument or stdin) and print the response frame.\n\
            \n\
            OPTIONS:\n\
            \x20 --http <url>            Resident daemon base URL override (loopback required, e.g. http://127.0.0.1:4242). Dev only.\n\
            \x20 --db <name>             Named estate; forces the serve-subprocess path.\n\
            \n\
            The explicit AI data path for a cloud agent whose only channel to this\n\
            Mac is a permissioned one-shot shell. One invocation performs one MCP\n\
            operation against the local estate and exits. stdout is exactly one JSON\n\
            value — no banners, no log lines; diagnostics go to stderr. Exit codes:\n\
            0 success, 2 tool error (isError true), 1 transport failure, 64 usage /\n\
            non-loopback --http. The estate never leaves this Mac: botLink talks to\n\
            the loopback daemon or spawns a local serve subprocess, nothing else.".into(),
        "botlink ping" => "Liveness + identity: moot_estate_ping plus transport attribution.\n\
            \n\
            USAGE: mootx01 botlink ping [--http <url>] [--db <name>]\n\
            \n\
            OPTIONS:\n\
            \x20 --http <url>            Resident daemon base URL override (loopback required, e.g. http://127.0.0.1:4242). Dev only.\n\
            \x20 --db <name>             Named estate; forces the serve-subprocess path.".into(),
        "botlink list" => "Emit the MCP tools/list result object; cursors are followed internally.\n\
            \n\
            USAGE: mootx01 botlink list [--http <url>] [--db <name>]\n\
            \n\
            OPTIONS:\n\
            \x20 --http <url>            Resident daemon base URL override (loopback required, e.g. http://127.0.0.1:4242). Dev only.\n\
            \x20 --db <name>             Named estate; forces the serve-subprocess path.".into(),
        "botlink call" => "Issue one ARIA tool call; stdout is the raw MCP result object.\n\
            \n\
            USAGE: mootx01 botlink call <verb> [--args <json>] [--http <url>] [--db <name>] [--key value ...]\n\
            \n\
            ARGUMENTS:\n\
            \x20 <verb>                  ARIA verb name without moot_ prefix, e.g. 'memory_search'.\n\
            \x20 [--key value ...]       Additional tool arguments as --key value pairs.\n\
            \n\
            OPTIONS:\n\
            \x20 --args <json>           Base argument object as JSON (--key value pairs override on collision).\n\
            \x20 --http <url>            Resident daemon base URL override (loopback required, e.g. http://127.0.0.1:4242). Dev only.\n\
            \x20 --db <name>             Named estate; forces the serve-subprocess path.".into(),
        "botlink rpc" => "Forward one raw JSON-RPC frame (argument or stdin) and print the response frame.\n\
            \n\
            USAGE: mootx01 botlink rpc [<frame>] [--http <url>] [--db <name>]\n\
            \n\
            ARGUMENTS:\n\
            \x20 [<frame>]               JSON-RPC 2.0 frame as a string. Omit to read from stdin to EOF.\n\
            \n\
            OPTIONS:\n\
            \x20 --http <url>            Resident daemon base URL override (loopback required, e.g. http://127.0.0.1:4242). Dev only.\n\
            \x20 --db <name>             Named estate; forces the serve-subprocess path.".into(),
        "proxy" => "Proxy stdin JSON-RPC frames to the resident daemon over loopback HTTP (for Claude Desktop).\n\
            \n\
            USAGE: mootx01 proxy [--daemon-url <url>]\n\
            \n\
            OPTIONS:\n\
            \x20 --daemon-url <url>      Resident daemon base URL. Default: read daemon.port file, else http://127.0.0.1:4242.".into(),
        "drain" => "Finish draining an estate's encode queue, then exit. The detached background finisher an stdio serve spawns when it exits with encode work still pending (T5); rarely run by hand.\n\
            \n\
            USAGE: mootx01 drain [--db <name>|<dir>/<name>]\n\
            \n\
            OPTIONS:\n\
            \x20 --db <name>|<dir>/<name>  Named estate or transient path to drain. Default: active estate.".into(),
        "reindex" => "Rebuild an estate's keyword (BM25) index in place, then exit. Each indexed drawer's keyword document is re-tokenised from its verbatim text plus its ssc_facts supplement; no drawer is re-imported and no vector is re-encoded. Idempotent. The repair for an estate whose keyword documents were built without the supplement.\n\
            \n\
            USAGE: mootx01 reindex --lane keyword [--db <name>|<dir>/<name>]\n\
            \n\
            OPTIONS:\n\
            \x20 --lane keyword          The lane to rebuild. keyword is the only lane; the full derived rebuild runs through moot_reindex and mootx01 upgrade.\n\
            \x20 --db <name>|<dir>/<name>  Named estate or transient path to reindex. Default: active estate.".into(),
        "dream" => "Run the due REM dreaming cycles, then one batch of each dreaming duty, then exit. The detached background finisher an stdio serve spawns on startup or exit when the dreaming queue has pending items; rarely run by hand.\n\
            \n\
            USAGE: mootx01 dream [--db <name>|<dir>/<name>]\n\
            \n\
            OPTIONS:\n\
            \x20 --db <name>|<dir>/<name>  Named estate or transient path to process dreaming jobs for. Default: active estate.".into(),
        "upgrade" => "Upgrade mootx01 to the latest release or a local build.\n\
            \n\
            After placing the binary, upgrade runs the install routine `mootx01 install` runs, in the new binary: config defaults, the required model packages (the Arctic span encoder, fetched and verified when absent or changed), plugin packages, permission tiers, the estate migration steps, then a restart of the registered services.\n\
            \n\
            USAGE: mootx01 upgrade [--from <path>] [--db <name>|<dir>/<name>] [--check] [--yes] [--no-restart] [--backfill-only]\n\
            \n\
            OPTIONS:\n\
            \x20 --from <path>           Path to the new binary to install (skips online check).\n\
            \x20 --db <name>|<dir>/<name>  Estate to upgrade: a registered name, or <dir>/<name> for a transient estate. Default: the active estate. A transient estate gets the estate migration steps only.\n\
            \x20 --check                 Print the latest available version and exit without downloading.\n\
            \x20 --yes                   Skip the confirmation prompt before downloading a new release.\n\
            \x20 --no-restart            Copy the binary but skip restarting the background agents.\n\
            \x20 --backfill-only         Run only the estate migration steps (schema 10 → 19 → 20 → 21 → 22 → 23 → 24 → 25, PostgreSQL storage layout, preference table migration, vault-class backfill, fact source re-grade repair, projection backfill, whole-record vacuum, shared-content reclaim, recall time convergence, ssc facts, dense pooling convergence, span encode, vector reclaim, derivation quality rank backfill, canonical payload convergence, model package install, template fact re-projection) then exit. No binary download, no install routine (no required-model fetch, no plugin convergence, no service manager), no prompts; the model package step fetches only what the models manifest shipped beside the binary names. For scripted and benchmark estates.".into(),
        "unlock" => "Authenticate and issue a sensitivity-tier grant to the resident daemon.\n\
            \n\
            USAGE: mootx01 unlock <private|secret>\n\
            \n\
            ARGUMENTS:\n\
            \x20 private                 Grant access to restricted-tier rows until local midnight.\n\
            \x20 secret                  Grant access to secret-tier rows for 30 minutes.\n\
            \n\
            Authentication (Linux/Windows): verifies the tier-specific PBKDF2 password stored in\n\
            <dataDir>/sensitivity_hashes.json. A tier with no password is sealed; set one with\n\
            `mootx01 db set-password restricted|secret`. Use `mootx01 lock` to revoke immediately.".into(),
        "lock" => "Revoke all sensitivity grants immediately (no authentication required).\n\
            \n\
            USAGE: mootx01 lock\n\
            \n\
            Calls the daemon's /api/control/lock endpoint and clears any active restricted\n\
            and secret grants for the current session. Reducing your own access is always\n\
            permitted — no identity verification is needed.".into(),
        "manager-lane" => "Open a manager lane setup window (set or reset the moot-mgr manager password).\n\
            \n\
            USAGE: mootx01 manager-lane setup\n\
            \n\
            Asks the running daemon, over its loopback setup-control port, for a setup\n\
            window and shows the setup code on the controlling terminal only: never on\n\
            stdout or stderr. Enter the code in moot-mgr within 5 minutes. With no\n\
            controlling terminal the command refuses and opens no window. A new window\n\
            replaces an open one; setting a password through it replaces the old one.".into(),
        "enable" => "Enable an optional feature on mootx01.\n\
            \n\
            USAGE: mootx01 enable <feature> [--yes] [--ingest-all]\n\
            \n\
            FEATURES:\n\
            \x20 memory-tool          Anthropic memory_20250818 adapter — governed /memories backend.\n\
            \x20                      Linux/Windows: sets MOOTX01_MEMORY_TOOL=1 in ~/.mootx01/features.env.\n\
            \x20 harness-memory       Harness Memory Mode — routes Claude Code memories into the MOOTx01 estate.\n\
            \x20                      Disables Claude Code auto-memory, installs a PreToolUse capture hook,\n\
            \x20                      and merges memory-governance text into ~/.claude/CLAUDE.md.\n\
            \x20                      Requires a reachable estate daemon (mootx01 serve). Consent-gated.\n\
            \n\
            OPTIONS:\n\
            \x20 -y, --yes            Skip confirmation prompts.\n\
            \x20 --ingest-all         Ingest all existing ~/.claude/projects/*/memory/ files without\n\
            \x20                      per-project prompts (harness-memory only). MOVE semantics:\n\
            \x20                      estate write confirmed before source deletion.".into(),
        "disable" => "Disable an optional feature on mootx01.\n\
            \n\
            USAGE: mootx01 disable <feature> [--yes] [--restore-all | --no-restore]\n\
            \n\
            FEATURES:\n\
            \x20 memory-tool          Remove MOOTX01_MEMORY_TOOL from ~/.mootx01/features.env.\n\
            \x20 harness-memory       Remove the capture hook, restore auto-memory setting, remove sentinel\n\
            \x20                      block from CLAUDE.md. Offers per-project restore of estate memories\n\
            \x20                      to ~/.claude/projects/*/memory/ (estate records kept forever).\n\
            \n\
            OPTIONS:\n\
            \x20 -y, --yes            Skip confirmation prompts.\n\
            \x20 --restore-all        Restore all harness memories to disk without per-project prompts.\n\
            \x20 --no-restore         Skip the restore offer entirely.".into(),
        "hook-capture" => "Claude Code PreToolUse hook entry point (not for direct use).\n\
            \n\
            USAGE: mootx01 hook-capture\n\
            \n\
            Reads a Claude Code PreToolUse JSON payload from stdin, intercepts writes\n\
            targeting ~/.claude/projects/*/memory/, posts the content to the MOOTx01\n\
            estate, then outputs an allow/deny JSON decision to stdout.\n\
            \n\
            Called automatically by the hook script installed at\n\
            ~/.mootx01/hooks/capture-harness-memory.sh when Harness Memory Mode is\n\
            enabled. Daemon-down fallback: ALLOW (estate write is preferred, but a\n\
            stray disk file is recoverable via the next ingest sweep).".into(),
        "codex-memory" => "Codex memory diagnostics and Chronicle import.\n\
            \n\
            USAGE: mootx01 codex-memory <subcommand>\n\
            \n\
            SUBCOMMANDS:\n\
            \x20 doctor               Report Codex/MOOT ownership, native memory settings, Chronicle, and estate posture.\n\
            \x20 import-chronicle     Import Codex Chronicle Markdown files as unconfirmed MOOT memories.\n\
            \n\
            OPTIONS (import-chronicle):\n\
            \x20 -y, --yes            Skip the confirmation prompt.".into(),
        other => format!("(no help for '{other}')"),
    }
}

#[cfg(test)]
#[path = "subcommand_usage_tests.rs"]
mod tests;
