//! commands/serve.rs — §4.1: host the ARIA MCP server.
//! This file keeps `run` and `runtime_estate_for_record` because serve's source-shape and residency
//! guards (serve/tests/source_shape.rs, serve/tests/residency_source_guard.rs) read their text here. The constants
//! stay with them because only `run` uses them. Every other
//! item is in serve/, declared here with its `mod` line and, where callers outside serve need it,
//! re-exported.
//!
//! Resolves the estate through the estate catalog, decides its at-rest posture,
//! then makes a single call into the runtime, which hosts the served estate
//! under its own host and each mount under one more: built with
//! `amk-community-hook`, `aria_mcp::runtime::run_mounted_with`, which also
//! hands a resident on-disk SQLite serve's community handler the served estate; without it,
//! `aria_mcp::runtime::run_mounted`. With that handler, the manager lane (and,
//! off the Mac, its setup-control port) runs over the runtime's dispatcher. The
//! `aria-mcp` dev binary calls `aria_mcp::runtime::run`, which is `run_mounted`
//! with no mounts, so both entry points run the same resident-daemon logic.
//!
//! Estate selection (nothing here computes a path):
//!   --db <name>        → the registered estate of that name
//!   --db <dir>/<name>  → the registered estate owning that directory, or a
//!                        transient estate there (plaintext, no federation or charters)
//!   (neither)          → the catalog's active estate
//!   --in-memory        → the in-memory backend; the estate lives and dies
//!                        with this process (accuracy-measurement posture)
//!
//! Mounts (`--mount <name>`, repeatable, HTTP only): each named registered estate
//! is served beside the served one by its own host. The install catalog's
//! recorded mounts (`mootx01 db mount`) are served too when this serve is HTTP,
//! not frozen, on the active estate, and not `--in-memory`. A mount is opened by
//! the same per-estate steps as the served estate, and the catalog is never written.
//!
//! Transport:
//!   --http auto   → hunt 4242 upward to the first free port (§3)
//!   --http <port> → exact; busy means exit 1, never hunt (§3)
//!   (neither)     → MOOTX01_HTTP_PORT env if the caller set it, else stdio
//!   --frozen      → MOOTX01_FROZEN=1 (the runtime's Dispatcher reads it and
//!                   refuses mutating tools, drops recall traces and reward
//!                   marks); this command spawns no detached dreamer or
//!                   drainer, never forwards to a live resident, and refuses
//!                   the combination with `--in-memory` before any catalog opens
//!                   (a frozen serve requires an existing estate), and HTTP
//!                   (the resident's autonomic governor is a background worker)
//!
//! Whatever port the daemon binds is written to `<configuration>/daemon.port`
//! and best-effort removed when the runtime returns (§3). The resident's PID
//! marker is `estate.pid` inside the estate it serves: "this estate is being
//! served" is a fact about the estate.

mod applied_recorded_names;
mod check_mount_name;
mod check_mounted_estate;
mod estate_open_error;
mod hunt;
mod known_private_paths;
mod live_resident;
mod lock_memory_from_swap;
mod mount_provenance;
mod mount_recovery;
mod mount_recovery_type;
mod mount_set_inputs;
mod port_free;
mod recorded_mounts_not_applied;
mod recorded_names;
mod refuse_serve;
mod remove_port_file;
mod report_runtime_skipped_mount;
mod report_runtime_skipped_mount_to;
mod report_skipped_mount;
mod report_skipped_mount_to;
mod runtime_mount_private_paths;
mod serve_creation_notice;
mod serve_mount_names;
mod serve_residency;
mod skipped_mount_line;
mod sqlite_estate_opening;

use std::path::PathBuf;
use std::process::ExitCode;

use aria_mcp::estate_host::EstatePidMarker;
use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::EstateOpening;
use aria_mcp::runtime::{parse_http_port, EstateMountSpec, HttpPortSetting, MountProvenance};
use aria_mcp::server::RuntimeEstate;
use genius_locus_kit::{
    EstateBackend, EstateCatalog, EstateOpenPosture, EstateRecord, EstateRecordKind,
};
use persistence_kit::{ResidencyHint, ResidentMemoryLedger};

use crate::cli::HttpMode;
use crate::core::daemon_client;
use crate::core::mcp_ownership;
use crate::core::paths;
use crate::core::release;
use crate::core::resident_marker::ResidentMarker;
use crate::core::update_advisor;
use crate::exit;
use super::pending_notice_line;
use super::serves_active_estate::serves_active_estate;
use applied_recorded_names::applied_recorded_names;
use check_mount_name::check_mount_name;
use check_mounted_estate::check_mounted_estate;
use hunt::hunt;
use known_private_paths::known_private_paths;
use lock_memory_from_swap::lock_memory_from_swap;
use mount_provenance::mount_provenance;
use mount_recovery::mount_recovery;
use mount_recovery_type::MountRecovery;
use mount_set_inputs::MountSetInputs;
use port_free::port_free;
use recorded_mounts_not_applied::recorded_mounts_not_applied;
use refuse_serve::refuse_serve;
use remove_port_file::remove_port_file;
use report_runtime_skipped_mount::report_runtime_skipped_mount;
use report_skipped_mount::report_skipped_mount;
use runtime_mount_private_paths::RUNTIME_MOUNT_PRIVATE_PATHS;
use serve_creation_notice::serve_creation_notice;
use serve_mount_names::serve_mount_names;
use sqlite_estate_opening::sqlite_estate_opening;

pub use estate_open_error::EstateOpenError;
pub(crate) use live_resident::live_resident;
pub(super) use report_runtime_skipped_mount_to::report_runtime_skipped_mount_to;
pub use serve_residency::ServeResidency;

/// How many ports above 4242 `auto` will probe before giving up.
const HUNT_RANGE: u16 = 100;
/// §3 default daemon port.
const DEFAULT_PORT: u16 = 4242;

pub fn run(
    db: Option<String>,
    http: Option<HttpMode>,
    frozen_flag: bool,
    in_memory: bool,
    mount: Vec<String>,
) -> ExitCode {
    let now_ms = crate::commands::wall_now_millis::wall_now_millis();
    // Install-wide files (the resident port file, bundled models) live in the
    // configuration directory; estate files live with the estate.
    let data = EstateCatalog::configuration_directory();

    // Frozen posture: `--frozen` wins, else MOOTX01_FROZEN=1. The flag is
    // translated into the environment variable so the runtime's Dispatcher,
    // constructed inside the runtime (`run_mounted_with` or `run_mounted`), derives
    // the same posture.
    let posture = EstatePosture::resolve(
        frozen_flag,
        std::env::var(EstatePosture::ENVIRONMENT_KEY).ok().as_deref(),
    );
    let frozen = posture.is_frozen();
    if frozen {
        std::env::set_var(EstatePosture::ENVIRONMENT_KEY, "1");
    }

    let http_requested = http.is_some()
        || parse_http_port("mootx01", std::env::var("MOOTX01_HTTP_PORT").ok().as_deref()) != HttpPortSetting::Unset;

    // `--mount` refusals 1 and 2 (§ 5.17). Both come before the port hunt and
    // before any estate opens; the frozen mount refusal precedes the stdio
    // mount refusal and the frozen `--in-memory` refusal below.
    if !mount.is_empty() {
        if frozen {
            return refuse_serve("mount refused", REFUSE_MOUNT_FROZEN, None);
        }
        if !http_requested {
            return refuse_serve("mount refused", REFUSE_MOUNT_STDIO, None);
        }
    }
    if frozen && in_memory {
        return refuse_serve("in-memory unavailable in frozen posture", REFUSE_IN_MEMORY_FROZEN, None);
    }

    // The install catalog, selected by no `--db`. An HTTP serve that is not frozen
    // reads it for the recorded mounts and to resolve `--mount` names. A frozen or
    // stdio serve mounts nothing, so it does not read it here.
    let install = if http_requested && !frozen {
        match crate::core::estate_open::catalog(None) {
            Ok(catalog) => Some(catalog),
            Err(e) => {
                let message = format!("mootx01 serve fatal: {e}");
                crate::core::platform_log::report_estate_fatal("estate catalog unavailable", None);
                eprintln!("{message}");
                return ExitCode::from(exit::FAILURE);
            }
        }
    } else {
        None
    };
    // `--mount` refusal 3: each value is a registered name of the install catalog,
    // checked in argv order. A `--db` never changes what a `--mount` name resolves to.
    // `given` holds the parsed lookup names in argv order: the selector drops a
    // trailing separator, so `--mount lab/` looks up `lab`. Keep `mount` unchanged
    // alongside it for runtime provenance: its spelling and position precede deduplication.
    let mut given: Vec<String> = Vec::new();
    if let Some(install) = &install {
        for value in &mount {
            match check_mount_name(install, value) {
                Ok(name) => given.push(name),
                Err(message) => return refuse_serve("mount refused", &message, Some(value.as_str())),
            }
        }
    }

    // The catalog is the one place that knows which estates exist and where.
    // `--db` selects a registered estate by name or attaches a transient one by
    // path; absent, the active estate serves.
    let record: EstateRecord = match crate::core::estate_open::catalog(db.as_deref()) {
        Ok(catalog) => catalog.active().clone(),
        Err(e) => {
            let message = format!("mootx01 serve fatal: {e}");
            crate::core::platform_log::report_estate_fatal("estate catalog unavailable", db.as_deref());
            eprintln!("{message}");
            return ExitCode::from(exit::FAILURE);
        }
    };
    let residency = ServeResidency::parse(&std::env::var("MOOTX01_RESIDENCY").unwrap_or_default());
    if let Some(warning) = &residency.warning {
        eprintln!("{warning}");
    }
    residency.apply(ResidentMemoryLedger::shared(), persistence_kit::physical_memory_bytes());

    // The mounted estates, decided before anything opens (§ 5.17). The set is
    // the recorded mounts when this serve applies them, then the `--mount` names.
    // Each mount is checked in set order: its directory first, then its live
    // resident. Both checks run before the served estate opens. A mount that fails
    // one is skipped and reported on stderr and as a platform-log warning (R-301):
    // it is not mounted, nothing is
    // written for it, and the serve carries on with the default estate and the
    // other mounts.
    // `recorded` is the recorded mounts this serve applies (`applied_recorded_names`):
    // none when `--db` selects a record other than the active one (another registered
    // estate or a transient path), or `--in-memory` is set. With
    // the parsed `--mount` names in `given` it picks a skipped mount's hint (`mount_recovery`):
    // `db unmount` for an applied recorded one, dropping its `--mount` argument for a
    // given one, both for a mount that is applied recorded and given.
    let (mount_names, notice_due, recorded) = match &install {
        Some(install) => {
            let active = install.active().name.clone();
            let mounted = install.mounted();
            let inputs = MountSetInputs {
                active: &active,
                mounted: &mounted,
                served: &record.name,
                serve_is_active: serves_active_estate(&record, install),
                http: http_requested,
                frozen,
                in_memory,
                argv: &given,
            };
            let recorded: Vec<String> = applied_recorded_names(&inputs).into_iter().map(str::to_owned).collect();
            (serve_mount_names(&inputs), recorded_mounts_not_applied(&inputs), recorded)
        }
        None => (Vec::new(), false, Vec::new()),
    };
    // Printed once the served set is decided and before any mount is checked, so an
    // operator reading the serve's stderr sees this notice before any mount report.
    if notice_due {
        eprintln!("mootx01 serve: recorded mounts not applied: serving '{}', not the active estate", record.name);
    }
    let mut mount_records: Vec<(EstateRecord, MountProvenance)> = Vec::new();
    let mut mount_private_paths: Vec<String> = Vec::new();
    for name in &mount_names {
        // Every set name has a record in this catalog: a `--mount` name is a parsed
        // name refusal 3 found registered in it, and a recorded name was checked when
        // the catalog loaded (`EstateCatalog::load` refuses a mounted list naming an
        // unregistered estate, and rename and remove keep that list in step). So this
        // miss is a guard that no serve reaches. Should it ever be reached, the mount is
        // skipped, not fatal, and its line names no command: `db unmount` cannot
        // remove an unregistered name, even if it came from the recorded list.
        let Some(mounted_record) = install.as_ref().and_then(|catalog| catalog.record_named(name)).cloned() else {
            let typed = format!("no estate named '{name}' is registered");
            report_skipped_mount(name, &typed, MountRecovery::NoCommand, None);
            continue;
        };
        mount_private_paths.extend(known_private_paths(&mounted_record));
        if let Err(message) = check_mounted_estate(&mounted_record) {
            report_skipped_mount(name, &message, mount_recovery(name, &recorded, &given), Some(&mounted_record));
            continue;
        }
        // The set is `recorded` then `given`. A recorded name is found in `recorded`
        // as is. A `given` name is the parsed name of a `mount` argument that parsed
        // without a path (refusal 3 refuses a path and stops the serve on any refusal,
        // so every argument contributed its name), and `mount_provenance` re-parses the
        // raw arguments the same way, so that argument, or an earlier one with the same
        // parsed name, matches. `None` is unreachable.
        let provenance = mount_provenance(name, &recorded, &mount).expect(
            "every set name is an applied recorded name (matched exactly) or a parsed --mount name whose raw argument re-parses to it",
        );
        mount_records.push((mounted_record, provenance));
    }

    // Keep the daemon's memory (incl. decrypted estate content held in RAM) out of
    // the swap file. Best-effort, and RAM only: at-rest protection is decided by each
    // estate's own posture. This runs after the whole-serve refusals above, so a serve
    // refused there never reaches this call and prints no mlockall warning (on macOS the
    // call reports failure and prints the warning), and before any estate's posture
    // resolves, which is the first point a key can be loaded.
    lock_memory_from_swap();

    // The estate the runtime opens. The record's kind decides identity,
    // federation, charter seeding and the at-rest posture; a transient estate
    // is plaintext with its identity in memory and holds exactly what was
    // imported into it. The posture is decided BEFORE the open and fails
    // closed: a ciphertext file whose key is missing is never reopened
    // plaintext and never given a fresh key (`mootx01 upgrade` migrates).
    let runtime_estate = if in_memory {
        // C1 (benchmark reset, RAM accuracy shape): the estate exists only for
        // this process. Intended for the benchmark harness; a durable estate
        // never selects it, and no environment value turns it on.
        //
        // Frozen with `--in-memory` is refused before the catalog opens, so
        // this arm is non-frozen. `--in-memory` serves a TRANSIENT estate whatever
        // the record above says. On this path the record is still resolved first,
        // so a bad `--db` is refused before the backend is chosen, but nothing that
        // outlives the process is minted: no federation identity, and no
        // charter drawers in the candidate pool a RAM benchmark arm measures.
        eprintln!(
            "mootx01 serve: IN-MEMORY backend (--in-memory) — \
             estate exists only for this process; accuracy-measurement posture \
             (transient: no federation, no charters)."
        );
        // The encoder settings come from the active record's settings
        // directory, as Swift `ServeCommand` reads them: a transient record's
        // own directory, so a benchmark never reads the user's live config.
        RuntimeEstate::InMemory {
            opening: EstateOpening {
                encoder_compute_units: aria_mcp::runtime::encoder_compute_units_for(&record),
                ..EstateOpening::TRANSIENT
            },
        }
    } else {
        match runtime_estate_for_record(&record, residency.hint) {
            Ok(estate) => estate,
            Err(e) => {
                crate::core::platform_log::report_estate_fatal(
                    "estate encryption posture unavailable", Some(&record.name));
                eprintln!("{}", e.served_line());
                return ExitCode::from(exit::FAILURE);
            }
        }
    };

    let mut mount_estates: Vec<(RuntimeEstate, PathBuf, MountProvenance)> = Vec::new();
    for (mounted_record, provenance) in mount_records {
        match runtime_estate_for_record(&mounted_record, residency.hint) {
            Ok(estate) => mount_estates.push((estate, mounted_record.pid_path(), provenance)),
            Err(e) => {
                let recovery = match &e {
                    EstateOpenError::PreEncryptionOrphan(_) => MountRecovery::NoCommand,
                    EstateOpenError::Posture(_) | EstateOpenError::PostureMismatch(_) => {
                        mount_recovery(&mounted_record.name, &recorded, &given)
                    }
                };
                report_skipped_mount(&mounted_record.name, &e.mount_reason(), recovery, Some(&mounted_record));
            }
        }
    }
    let on_disk = !in_memory && record.backend == EstateBackend::Sqlite;

    // Transport selection + port hunting (§3).
    let bound_port: Option<u16> = match http {
        Some(HttpMode::Port(p)) => {
            // Explicit means exact: fail if busy, never hunt.
            if !port_free(p) {
                eprintln!(
                    "mootx01: port {p} is in use and was requested explicitly; \
                     not hunting. Free the port or use --http auto."
                );
                return ExitCode::from(exit::FAILURE);
            }
            std::env::set_var("MOOTX01_HTTP_PORT", p.to_string());
            Some(p)
        }
        Some(HttpMode::Auto) => match hunt(DEFAULT_PORT, HUNT_RANGE) {
            Some(p) => {
                if p != DEFAULT_PORT {
                    eprintln!("mootx01: port {DEFAULT_PORT} busy; hunted to {p}");
                }
                std::env::set_var("MOOTX01_HTTP_PORT", p.to_string());
                Some(p)
            }
            None => {
                eprintln!(
                    "mootx01: no free port in {DEFAULT_PORT}–{}",
                    DEFAULT_PORT + HUNT_RANGE
                );
                return ExitCode::from(exit::FAILURE);
            }
        },
        None => match parse_http_port("mootx01", std::env::var("MOOTX01_HTTP_PORT").ok().as_deref()) {
            HttpPortSetting::Unset => None,
            HttpPortSetting::Port(p) => Some(p),
            HttpPortSetting::Refused(r) => {
                eprintln!("{}", r.message());
                return ExitCode::from(exit::FAILURE);
            }
        },
    };

    // Forward, don't collide. If this is an stdio serve and a LIVE resident
    // already serves THIS estate, forward stdin JSON-RPC to it over loopback HTTP
    // (the same bridge `mootx01 proxy` uses) instead of opening the estate as a
    // second direct writer. "Same estate" = the marker in THIS estate's
    // directory naming a live resident (its pid AND its start token, so a
    // recycled pid never counts), and the forward goes to the port that
    // resident recorded, never to whichever daemon holds the install's port
    // (a marker written before the port line existed falls back to it).
    // Liveness of the daemon = that port answering on loopback.
    let pid_file = record.pid_path();
    if let Some(resident) = (bound_port.is_none() && on_disk).then(|| live_resident(&pid_file)).flatten() {
        let port = resident.port.unwrap_or_else(daemon_client::resolved_port);
        if daemon_client::alive(port) {
            // A frozen serve never forwards: the resident is a live,
            // mutating server and forwarding would hand the client
            // exactly what the flag promised it would not get.
            if frozen {
                let message = format!(
                    "mootx01 serve fatal: a live resident already serves this estate on 127.0.0.1:{port}; a frozen serve cannot forward to a live daemon. Stop the resident or freeze a clone."
                );
                crate::core::platform_log::report_estate_fatal(
                    "live resident prevents frozen serve", Some(&record.name));
                eprintln!("{message}");
                return ExitCode::FAILURE;
            }
            eprintln!(
                "mootx01: a live resident already serves this estate \u{2014} forwarding stdio to the daemon on 127.0.0.1:{port} instead of opening a second writer (T4)"
            );
            return crate::commands::proxy::run(Some(format!("http://127.0.0.1:{port}")));
        }
        eprintln!(
            "mootx01: a resident PID is recorded for this estate but none is reachable on 127.0.0.1:{port} (stale marker) \u{2014} opening the estate directly"
        );
    }

    // Frozen + HTTP is refused rather than served half-frozen: the resident
    // daemon's autonomic governor is a background worker by definition. Frozen
    // with `--in-memory` has already been refused before the catalog opens.
    if frozen {
        if bound_port.is_some() {
            let message = EstatePosture::frozen_http_refusal_line("mootx01 serve");
            crate::core::platform_log::report_estate_fatal(
                "HTTP transport unavailable in frozen posture", Some(&record.name));
            eprintln!("{message}");
            return ExitCode::FAILURE;
        }
        eprintln!("mootx01 serve: {}", EstatePosture::FROZEN_LOG_LINE);
    }

    // The community handler is built only for the resident on-disk SQLite serve
    // (`served_community_handler_for`); the manager lane, started below with the
    // runtime's dispatcher, dispatches the community tools. Its sidecars' folder
    // is created before the port file and marker are written; a folder that cannot be created
    // refuses the serve, as Swift's resident refuses with
    // `daemon-state-directory-unavailable` (CommunityResidentMain.swift).
    #[cfg(feature = "amk-community-hook")]
    let community_handler =
        match super::served_community_handler_for::served_community_handler_for(
            bound_port.is_some() && on_disk,
            &record.database_path(),
            &crate::community::community_layout_dir::community_layout_dir(),
        ) {
            Ok(handler) => handler,
            Err((layout_dir, error)) => {
                let message = format!(
                    "mootx01 serve fatal: daemon-state-directory-unavailable: cannot create {}: {error}",
                    layout_dir.display()
                );
                return refuse_serve("daemon-state-directory-unavailable", &message, Some(&record.name));
            }
        };

    // §3: whatever port the daemon binds is written to daemon.port and removed
    // on clean shutdown. The resident daemon also writes `estate.pid` into the
    // estate it serves (status reports it; a stdio serve reads it for forwarding)
    // and enforces the single-writer rule: one resident AutonomicGovernor per
    // estate. Two liveness tests, one per file. The marker names a live resident
    // by pid, process image and start token (ResidentMarker::names_live_resident),
    // and a stdio serve forwards only to that. The daemon.port check asks whether
    // the recorded port answers on loopback (daemon_client::alive), portable where
    // kill(pid, 0) is not. An stdio serve either forwards to a live resident (see
    // above) or opens the estate directly; it files none of these markers. A marker
    // is written only for an on-disk SQLite served estate (`on_disk`): an in-memory estate
    // exists only for this process, and a PostgreSQL-backed served estate takes no marker
    // here. A mount always carries a marker, because the live-resident check of § 5.17
    // reads the marker of each mount.
    let port_file = paths::daemon_port_file(&data);
    if let Some(p) = bound_port {
        if let Some(prev) = paths::read_port_file(&port_file) {
            // Liveness = a real mootx01 daemon ANSWERS on the recorded port,
            // not merely that the port is occupied (`!port_free(prev)` is true
            // for ANY listener and would falsely refuse to start).
            if prev != p && daemon_client::alive(prev) {
                eprintln!(
                    "mootx01: estate is already served by a live resident daemon \
                     on port {prev}. One resident writer per estate \u{2014} stop it first."
                );
                return ExitCode::from(exit::FAILURE);
            }
        }
        if let Err(e) = paths::write_port_file(&port_file, p) {
            eprintln!(
                "mootx01: cannot write port file {}: {e} (continuing)",
                port_file.display()
            );
        }
        // The marker carries the pid, its start token and the bound port
        // (ResidentMarker), so a reader can tell this process from a later
        // holder of the same pid and forward to this port.
        if on_disk {
            let _ = std::fs::create_dir_all(&record.directory);
            let _ = ResidentMarker::current(p).write(&pid_file);
        }
    }

    // A stdio serve spawns no background process (§ DUTY_LIFECYCLE): no
    // startup, exit, or periodic dreamer, no exit drainer. A caller that wants
    // debt paid runs `mootx01 drain` or `mootx01 dream`.

    // The plugin version-skew advisory is computed once at startup (not
    // per-call). Empty whenever no plugin is detected or its version matches
    // this binary — the common case, which leaves ping/status unchanged.
    let version_skew = mcp_ownership::version_skew_advisory(
        "mootx01@mootx01",
        env!("CARGO_PKG_VERSION"),
        &crate::core::home_dir::home_dir(),
    )
    .unwrap_or_default();

    // Upstream-release advisory (`update_available` in ping/status):
    // resident daemons only. A resident outlives releases, so this must be
    // evaluated lazily at ping/status time — UpdateAdvisor rate-limits the
    // release-feed probe to once per 24h (and honors the
    // MOOTX01_NO_UPDATE_CHECK kill switch) and collapses failures to
    // silence. stdio one-shots stay network-free on purpose: ping is
    // documented as returning immediately, and an offline probe timeout
    // there would break that; every plugin-capable host talks to the
    // resident over HTTP anyway. The probe itself is bounded
    // (curl --max-time 4) because it runs behind the dispatcher mutex.
    // Mirrors Swift ServeCommand's `residentPort != nil` gate.
    let update_advisory: Option<aria_mcp::dispatcher::UpdateAdvisoryProvider> =
        if bound_port.is_some() {
            let advisor = std::sync::Arc::new(update_advisor::UpdateAdvisor::new(
                env!("CARGO_PKG_VERSION"),
                Box::new(|| {
                    let latest = release::latest_version_within(Some(4)).ok()?;
                    // Newer-only gating: the advisor renders whatever tag it
                    // is handed, so equal/older/unparsable must collapse to
                    // None here. Leading v restored for display parity with
                    // the Swift leg (which surfaces the raw GitHub tag).
                    match release::is_newer(&latest, env!("CARGO_PKG_VERSION")) {
                        Some(true) => Some(format!("v{latest}")),
                        _ => None,
                    }
                }),
            ));
            Some(std::sync::Arc::new(move || advisor.advisory()))
        } else {
            None
        };

    // Each mount's host writes the same `estate.pid` contents the served estate's
    // marker has: this process and the port it bound. Mounts exist only over HTTP,
    // which always binds a port here, so the empty arm is never a served mount.
    let mounts: Vec<EstateMountSpec> = match bound_port {
        Some(port) => mount_estates
            .into_iter()
            .map(|(estate, pid_path, provenance)| EstateMountSpec {
                estate,
                marker: Some(EstatePidMarker {
                    path: pid_path,
                    contents: ResidentMarker::current(port).file_text(),
                }),
                provenance,
            })
            .collect(),
        None => {
            debug_assert!(mount_estates.is_empty(), "mounts need the resident transport");
            Vec::new()
        }
    };

    *RUNTIME_MOUNT_PRIVATE_PATHS.write().unwrap_or_else(std::sync::PoisonError::into_inner) = mount_private_paths;
    aria_mcp::runtime::install_mount_skip_reporter(report_runtime_skipped_mount);
    // The gate liveness exit (S-617 item 2, S-628) is HTTP only: a stdio serve has
    // no request gate. It is installed before serving, because a gate built earlier
    // has no monitor. The mount list is every mount handed to the runtime; each mount
    // the runtime skips has its marker kept (report_runtime_skipped_mount), so the exit
    // removes only the opened mounts' markers, as Swift's does.
    if bound_port.is_some() {
        super::serve_gate_liveness_exit::install_serve_gate_liveness_exit(
            on_disk.then(|| pid_file.clone()),
            mounts.iter().map(|mount| mount.marker.as_ref().map(|marker| marker.path.clone())).collect(),
            port_file.clone(),
        );
    }

    // Host the runtime. Does not return until the transport stops.
    // The recall settings come from the served estate's preferences table, for
    // every backend, as Swift `ServeCommand` reads them.
    #[cfg(not(feature = "amk-community-hook"))]
    aria_mcp::runtime::run_mounted("mootx01", &version_skew, update_advisory, runtime_estate, true, mounts, now_ms);
    // The manager lane starts only with a community handler, so only for the
    // resident on-disk serve; it stops when the dispatcher's open lane stops, and
    // here once the runtime returns. A failure exit inside the runtime skips this
    // stop and the removals below, so the lane's port files can be left behind;
    // the gate liveness exit removes daemon.port, estate.pid and the opened mounts'
    // markers itself, but not the lane's port files.
    #[cfg(feature = "amk-community-hook")]
    let (lane_handler, mut lane_run) = (community_handler.clone(), None);
    #[cfg(feature = "amk-community-hook")]
    aria_mcp::runtime::run_mounted_with(
        "mootx01",
        &version_skew,
        update_advisory,
        runtime_estate,
        true,
        mounts,
        now_ms,
        community_handler,
        |dispatcher, capability| {
            if let Some(handler) = lane_handler {
                lane_run = Some(super::start_served_manager_lane::start_served_manager_lane(dispatcher, handler, capability));
            }
        },
    );
    #[cfg(feature = "amk-community-hook")]
    if let Some(run) = lane_run {
        run.stop();
    }
    RUNTIME_MOUNT_PRIVATE_PATHS.write().unwrap_or_else(std::sync::PoisonError::into_inner).clear();

    if bound_port.is_some() {
        remove_port_file(&port_file);
        if on_disk {
            let _ = std::fs::remove_file(&pid_file);
        }
    }
    ExitCode::from(exit::OK)
}

/// `serve --mount` with the frozen posture, from `--frozen` or MOOTX01_FROZEN=1
/// (§ 5.17 refusal 1). The frozen refusal is named before the stdio one.
const REFUSE_MOUNT_FROZEN: &str = "mootx01 serve fatal: --mount cannot be combined with --frozen / MOOTX01_FROZEN=1 \u{2014} a frozen serve mounts only the default estate.";

/// CLI SPEC § 5.4: frozen with `--in-memory` cannot serve an existing estate.
/// A frozen serve writes nothing (ARIA_MCP_SERVER_SPEC § 7.1 item 3), so this
/// refusal precedes the catalog open, which can create configuration files.
const REFUSE_IN_MEMORY_FROZEN: &str = "mootx01 serve fatal: --in-memory cannot be combined with --frozen / MOOTX01_FROZEN=1 \u{2014} a frozen serve requires an existing estate.";

/// `serve --mount` with no HTTP transport (§ 5.17 refusal 2).
const REFUSE_MOUNT_STDIO: &str = "mootx01 serve fatal: --mount needs the resident daemon (--http / MOOTX01_HTTP_PORT); a stdio serve opens only the default estate.";

pub fn runtime_estate_for_record(record: &EstateRecord, hint: ResidencyHint) -> Result<RuntimeEstate, EstateOpenError> {
    match &record.backend {
        EstateBackend::Postgresql { connection_string } => {
            eprintln!("mootx01 serve: estate '{}' on PostgreSQL", record.name);
            if hint == ResidencyHint::DiskBacked {
                eprintln!("mootx01 serve: estate '{}' on PostgreSQL ignores the disk residency hint", record.name);
            }
            Ok(RuntimeEstate::Postgresql {
                connection_string: connection_string.clone(),
                opening: EstateOpening::for_record(record),
            })
        }
        EstateBackend::Sqlite => {
            let registered = record.kind == EstateRecordKind::Registered;
            persistence_kit::check_pre_encryption_orphan(&record.database_path())
                .map_err(|e| EstateOpenError::PreEncryptionOrphan(e.to_string()))?;
            let (open_posture, config, _key_origin, declaration) = EstateOpenPosture::resolve_with_key_origin(record)
                .map_err(|e| EstateOpenError::Posture(e.to_string()))?;
            declaration.map_or(Ok(()), |declared| EstateOpenPosture::require_requested_posture(record, declared))
                .map_err(EstateOpenError::PostureMismatch)?;
            if let Some(line) = pending_notice_line("serve", &open_posture) {
                eprintln!("{line}");
            }
            if !registered {
                eprintln!("mootx01 serve: transient estate — identity in memory, no federation, no charters");
            } else if let Some(line) = serve_creation_notice(record, open_posture.kind) {
                eprintln!("{line}");
            }
            eprintln!(
                "mootx01 serve: estate '{}' [{}] at {}",
                record.name,
                if registered { "registered" } else { "transient" },
                record.directory.display()
            );
            Ok(RuntimeEstate::Sqlite {
                opening: sqlite_estate_opening(EstateOpening::for_record(record), hint),
                encryption_config: config,
                record: record.clone(),
            })
        }
    }
}

#[cfg(test)]
mod tests;
