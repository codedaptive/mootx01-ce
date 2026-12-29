//! `Command`: a fully parsed `mootx01` invocation.

use super::{BotLinkSub, DbCommand, ExistingDbArg, FactsCommand, HttpMode, InstallDepthArg, Location, ManagerLaneSub, ModelsCommand, PreferenceCommand};

/// A fully parsed invocation.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// §4.1 serve [--db <name>|<dir>/<name>] [--http <port|auto>] [--frozen] [--in-memory]
    ///             [--mount <name>]...
    /// `mount` is every `--mount` value in argv order, empty when none was given.
    Serve { db: Option<String>, http: Option<HttpMode>, frozen: bool, in_memory: bool, mount: Vec<String> },
    /// §4.2 install [--target <ids>] [--location global|local] [--yes]
    ///              [--mode server|skills|plugin]
    ///              [--grant-permissions] [--no-permissions] [--no-mgr] [--no-daemon]
    ///              [--vault-on | --vault-off] [--reuse-db | --replace-db] [--no-encrypt]
    Install {
        target: Option<Vec<String>>,
        location: Location,
        yes: bool,
        /// Write EVERY tool to permissions.allow (full auto-approval). Without it
        /// the install writes TIERED defaults (allow/ask/deny by capability).
        grant_permissions: bool,
        no_permissions: bool,
        no_mgr: bool,
        no_daemon: bool,
        /// True when vault is enabled (default). False when --vault-off is passed.
        /// --vault-on is a no-op (vault is on by default) but is accepted for
        /// symmetry and to let users be explicit. If both flags are given,
        /// vault_on=false (--vault-off wins — the safer choice).
        vault_on: bool,
        /// Integration depth (§4.4). None when `--mode` was not supplied — the
        /// command then prompts (interactive) or defaults to plugin (`--yes` /
        /// non-interactive). Some(_) when `--mode server|skills|plugin` is given.
        depth: Option<InstallDepthArg>,
        /// What to do when an estate database already exists at install time.
        /// None → prompt when interactive, leave everything untouched when not.
        /// Some(Reuse) → adopt the existing database as the default estate and
        /// reset the moot-mgr history store. Some(Replace) → move the existing
        /// default estate and the moot-mgr store to the platform trash so a
        /// fresh database is created on first serve.
        db: Option<ExistingDbArg>,
        /// Record the at-rest encryption opt-out for the DEFAULT estate
        /// (marker file beside the estate; honored on first create only).
        /// Default is encrypted; `mootx01 upgrade` encrypts an opted-out
        /// estate later. Same flag shape as `db create --no-encrypt`.
        no_encrypt: bool,
    },
    /// §4.3 uninstall [--target <ids>] [--location global|local] [--yes] [--purge]
    Uninstall {
        target: Option<Vec<String>>,
        location: Option<Location>,
        yes: bool,
        purge: bool,
    },
    /// §4.4 db <create|list|open|delete>
    Db(DbCommand),
    /// preference <list|get|set> [--db <name>|<dir>/<name>] — the user-owned
    /// estate switches (`EstatePreferenceKey`), each stored as `on`/`off`.
    Preference(PreferenceCommand),
    /// facts floor [VALUE] [--db <name>|<dir>/<name>] — the estate-wide fact
    /// confidence floor (contract 2.0.0 C17): print it, or set it in [0, 1].
    Facts(FactsCommand),
    /// recall-effort [LEVEL] [--db <name>|<dir>/<name>] — the server's recall
    /// effort (low, medium, high, ultra): print it, or set it.
    RecallEffort { value: Option<String>, db: Option<String> },
    /// candidate-pick [PICK] [--db <name>|<dir>/<name>] — the server's
    /// cross-encoder candidate pick (score, legacy): print it, or set it.
    CandidatePick { value: Option<String>, db: Option<String> },
    /// jev-judge [on|off] [--key-stdin] [--clear-key] [--allow-plaintext-key]
    /// [--db <name>|<dir>/<name>] — the optional cloud fact judge (Jev): print
    /// the setting, turn it on or off, read its TypeSafe API key from stdin
    /// (refused on an estate that stores in clear without the opt-in), or clear
    /// the key.
    JevJudge { judge: Option<String>, key_stdin: bool, clear_key: bool, allow_plaintext_key: bool, db: Option<String> },
    /// models install <id>|--defaults [--manifest <path|url>] [--db <name>|<dir>/<name>]:
    /// the fact-extraction model packages a models manifest names.
    Models(ModelsCommand),
    /// §4.5 status
    Status,
    /// §4.6 query <verb> [--db <name>|<dir>/<name>] [--json] [-- <args...>]
    Query { verb: String, db: Option<String>, json: bool, args: Vec<String> },
    /// botlink <ping|list|call|rpc> [--http <url>] [--db <name>]
    BotLink { sub: BotLinkSub, http: Option<String>, db: Option<String> },
    /// §4.7 proxy [--daemon-url <url>]
    Proxy { daemon_url: Option<String> },
    /// drain [--db <name>] — finish draining an estate's encode queue, then exit
    /// (the detached background finisher an stdio serve spawns on exit).
    Drain { db: Option<String> },
    /// reindex --lane keyword [--db <name>|<dir>/<name>] — rebuild every
    /// drawer's BM25 document (verbatim text plus the ssc_facts supplement)
    /// on a populated estate, then exit. No re-import, no re-encode.
    Reindex { lane: String, db: Option<String> },
    /// dream [--db <name>] — run the due REM dreaming cycles, then one batch of each dreaming duty, then exit
    /// (the detached background finisher an stdio serve spawns on startup/exit
    /// when the dreaming queue has pending items).
    Dream { db: Option<String> },
    /// §4.8 upgrade [--from <path>] [--db <name>|<dir>/<name>] [--check] [--yes] [--no-restart] [--backfill-only]
    Upgrade { from: Option<String>, db: Option<String>, check: bool, yes: bool, no_restart: bool, converge_only: bool, backfill_only: bool },
    /// out-of-band sensitivity grants unlock <private|secret>
    /// Authenticate and issue an in-RAM sensitivity-tier grant to the daemon.
    /// "private" maps to the restricted tier; "secret" to the secret tier.
    /// Always operates on the active estate's daemon; --db has no spec entry.
    Unlock { tier: String },
    /// out-of-band sensitivity grants lock — revoke all sensitivity grants (no auth required).
    Lock,
    /// manager-lane setup — open a manager lane setup window through the
    /// daemon's setup-control port; the code goes to the controlling terminal only.
    ManagerLane { sub: ManagerLaneSub },
    /// enable <feature> [--yes] [--ingest-all]
    ///
    /// Supported features:
    ///   memory-tool      Anthropic memory_20250818 adapter — governed /memories backend
    ///   harness-memory   Route Claude Code project-memory writes into the estate
    Enable { feature: String, yes: bool, ingest_all: bool },
    /// disable <feature> [--yes] [--restore-all | --no-restore]
    ///
    /// Supported features: same set as `enable`.
    Disable { feature: String, yes: bool, restore_all: bool, no_restore: bool },
    /// hook-capture — Claude Code PreToolUse hook entry point.
    ///
    /// Reads the tool-call JSON payload from stdin, captures memory writes to
    /// the estate, and outputs an allow/deny JSON decision to stdout.  Called
    /// by the hook script installed at ~/.mootx01/hooks/capture-harness-memory.sh.
    /// Not intended for direct user invocation.
    HookCapture,
    /// codex-hook <event> — Codex lifecycle adapter entry point.
    CodexHook { event: String },
    /// codex-memory doctor — Codex/MOOT posture diagnostics.
    CodexMemoryDoctor,
    /// codex-memory import-chronicle [--yes] — Chronicle Markdown importer.
    CodexMemoryImportChronicle { yes: bool },
    /// --version on the root command.
    Version,
    /// --help / help on the root command (prints usage, exits 0).
    Help,
    /// help <subcommand> / <subcommand> --help.
    HelpFor(&'static str),
}
