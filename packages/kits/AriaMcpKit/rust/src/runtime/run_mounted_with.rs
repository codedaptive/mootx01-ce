//! `run_mounted_with`, the serve's entry point. Over the 150-line limit: its body is one
//! sequence (posture checks, the default open, the mount loop, the telemetry wiring, the
//! transport select and the host stops) that cannot be split without a logic edit.
//! `OBSERVER_WINDOW_CAPACITY` lives here beside its one user.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::dispatcher::Dispatcher;
use crate::estate_host::{EstateHost, EstateHostConfig, EstateHostOwnership};
use crate::http_server::{
    bind_loopback, monitoring_control_for, run_http_dispatcher, GLOBAL_4XX_COUNTER, GLOBAL_5XX_COUNTER, GLOBAL_INFLIGHT_COUNTER,
    GLOBAL_INFLIGHT_HWM, GLOBAL_LATENCY_FAST, GLOBAL_LATENCY_MID, GLOBAL_LATENCY_NS_TOTAL,
    GLOBAL_LATENCY_SLOW, GLOBAL_RPC_COUNTER, GLOBAL_SHED_COUNTER,
};
use crate::server::{RuntimeEstate, ServerConfig};

use super::connection_secret_of::connection_secret_of;
use super::{
    configure_onnx_runtime_from_settings, describe_stop, dispatcher_hand_off, frozen_http_refusal_message,
    frozen_http_refused, http_bind_failure_line, http_serve_failure_line, install_recall_settings,
    monitoring_flag_for_wiring, mount_skip_line, observer_should_enable, open_default_estate,
    parse_http_port, parse_max_body_bytes, report_mount_skip, serve_stdio, served_directory_key,
    served_repeat, settings_directory_of, stats_store_path, validate_mounts, EstateFileKey,
    EstateMountSpec, HttpPortSetting, MountSkipReason, MountSkipReport, OpenedMount,
};

/// Bound for the observer program's in-process recent window.
/// 256 samples proves liveness and shows a recent slice without retaining
/// meaningful memory.
const OBSERVER_WINDOW_CAPACITY: usize = 256;

/// Run the server to completion. See the `runtime` module docs. The `banner` is the
/// stderr identity line (e.g. "aria-mcp" or "mootx01"), so logs say who is
/// hosting the runtime. `version_skew` is the plugin-ownership rule's advisory,
/// empty when the caller detected no plugin/binary version mismatch (the common
/// case, and the only option for `aria-mcp-server`, which has no plugin
/// concept), or the advisory text to surface verbatim in `moot_estate_ping` /
/// `moot_estate_status`. The caller computes it (this kit does not read
/// `~/.claude/plugins/` or know a product version itself; see
/// `mootx01-cli`'s `commands::serve::version_skew_advisory`).
///
/// `update_advisory` is the upstream-release advisory provider surfaced as
/// an `update_available:` line by ping/status (see
/// `crate::dispatcher::UpdateAdvisoryProvider`). The caller owns the
/// network boundary, rate limiting, and the resident-only gate. Pass
/// `None` from stdio one-shots and hosts with no release feed (the
/// aria-mcp dev server).
///
/// `install_recall_settings` installs the server's recall settings
/// (`recall.effort`, `recall.candidate_pick`) from the served estate's
/// preferences table once it is open, and the recall settings tools then
/// write to that table: the product serve passes `true`. `false` installs
/// nothing: recall runs low / score and a set is refused with
/// `recall_settings_unavailable` (the aria-mcp dev server). The slot is
/// coordinator-wide and points at the default estate; mounts never change it.
///
/// `mounts` are estates served beside the default. Each is opened into the
/// default's coordinator and run by its own `EstateHost` (owner: the host, so
/// stopping it closes the estate and removes its marker); the default runs
/// under a host too, owned by this function (its estate is never closed here).
/// Mounts need the resident HTTP transport and a non-frozen posture
/// (`validate_mounts`); that refusal describes the whole serve, so it prints
/// one stderr line and exits with status 1 before any estate opens. A default
/// estate that cannot open exits with status 1 too. Mounts then open one by
/// one (R-301): a mount whose SQLite directory is already served, whose
/// `estate.sqlite` matches a served file's canonical path (or, on Unix, device
/// and inode), or whose open fails (the coordinator refuses a repeated estate UUID
/// there) is skipped with one stderr line (`mount_skip_line`), handed to the
/// reporter installed by `install_mount_skip_reporter`, and the serve goes on
/// with the others; a skip never closes another mount and never changes the
/// exit. When the transport stops, every mount's host is stopped, then the
/// default's.
///
/// Process-wide state stays here, outside every host: the Intellectus install,
/// the stats store, the server-metrics thread, the recall-settings install and
/// the transport.
///
/// `community_handler` is how a host hands its community tools to the
/// dispatcher (`ServerConfig::community_handler`, set once the default estate
/// opens). Before the dispatcher is built, its `attach_estate` is called once
/// with the default estate's coordinator and handle (never a mount's), so the
/// handler never opens that estate itself. Only
/// `Dispatcher::handle_authenticated` reaches its tools, and neither lane this
/// runtime serves calls that: the open HTTP and stdio lanes call `handle`. The
/// holder of the dispatcher `on_dispatcher` receives may call it, with a lane
/// from the capability it receives beside it.
///
/// `on_dispatcher` receives the one dispatcher this serve builds
/// (`dispatcher_hand_off::hand_off`), the same `Arc` the transport serves, and
/// the serve's one `ManagerLaneCapability`, the only way outside this crate
/// and a `test-seams` build to open manager sessions
/// (`AuthenticatedLane::manager_session`). It
/// is called once, after `attach_estate` and before the transport starts: in
/// HTTP mode once the stats store is wired and the hosts are listed, after the
/// listener is bound. Its `Dispatcher::stop_signal` closes as soon as the open
/// lane stops: when the HTTP transport returns (`Ok` or `Err`) or stdin hits
/// EOF, before any host stops and before the failure exit. The HTTP transport
/// serves until it fails, so in HTTP mode the signal closes only on transport
/// failure (or when this function unwinds).
#[allow(clippy::too_many_arguments)]
pub fn run_mounted_with(
    banner: &str,
    version_skew: &str,
    update_advisory: Option<crate::dispatcher::UpdateAdvisoryProvider>,
    estate: RuntimeEstate,
    install_recall_settings: bool,
    mounts: Vec<EstateMountSpec>,
    now_ms: i64,
    community_handler: Option<Arc<dyn crate::community_handler::CommunityToolHandler>>,
    on_dispatcher: impl FnOnce(Arc<Dispatcher>, crate::community_handler::ManagerLaneCapability) + Send,
) {
    eprintln!("{banner}: starting Rust MCP server");
    let raw = std::env::var("MOOTX01_HTTP_PORT").ok();
    let http_port: Option<u16> = match parse_http_port(banner, raw.as_deref()) {
        HttpPortSetting::Unset => None,
        HttpPortSetting::Port(port) => Some(port),
        HttpPortSetting::Refused(refusal) => {
            eprintln!("{}", refusal.message());
            std::process::exit(1);
        }
    };
    if frozen_http_refused(
        crate::estate_posture::EstatePosture::from_process_environment(),
        raw.as_deref().unwrap_or_default(),
    ) {
        eprintln!("{}", frozen_http_refusal_message(banner));
        std::process::exit(1);
    }
    let http_mode = http_port.is_some();
    let frozen = crate::estate_posture::EstatePosture::from_process_environment().is_frozen();
    if let Err(reason) = validate_mounts(mounts.len(), http_mode, frozen) {
        eprintln!("{banner} fatal: {reason}");
        std::process::exit(1);
    }
    let connection_secret = connection_secret_of(&estate);
    let (default_directory, default_database) = match &estate {
        RuntimeEstate::Sqlite { record, .. } => (Some(record.directory.clone()), Some(record.database_path())),
        _ => (None, None),
    };
    // The default estate's settings directory (see `settings_directory_of`).
    let fact_settings_directory = settings_directory_of(&estate);
    // Read before `estate` moves into the server config below; the telemetry
    // wiring further down keys on it.
    let is_transient = matches!(
        &estate,
        crate::server::RuntimeEstate::Sqlite { record, .. }
            if record.kind == genius_locus_kit::EstateRecordKind::Transient
    );
    // Duty limits and the Signal 14 cadence come from the same settings
    // directory (§ DUTY_LIFECYCLE).
    let duty_settings = moot_product_identity::settings::load(&fact_settings_directory);
    // Configure before the default opens; mounts open later through
    // `config.registry`, after that configuration too.
    // Exits with a nonzero code when the estate cannot be opened (an
    // unreachable PostgreSQL estate fails fast here).
    let mut config = match open_default_estate(
        estate,
        &fact_settings_directory,
        configure_onnx_runtime_from_settings,
        ServerConfig::for_estate,
    ) {
        Ok(config) => config,
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(1);
        }
    };
    // Inject the host identity so rows filed by this server are stamped with
    // the correct source. The banner ("mootx01" for the product binary and the
    // aria-mcp dev binary alike) is the canonical name for whichever binary is
    // hosting the runtime.
    config.registry.server_identity = banner.to_owned();
    // The MCP `serverInfo.name` reported to the client must match the host
    // identity, so the product (`mootx01 serve`) reports its own name
    // ("mootx01") to an MCP client. Drive it from the banner.
    config.server_name = banner.to_owned();
    config.version_skew = version_skew.to_owned();
    config.update_advisory = update_advisory;
    config.community_handler = community_handler;

    // The recall settings (`recall.effort`, `recall.candidate_pick`), rows of
    // the served estate's preferences table, installed before the first call;
    // the MCP tools persist to the same table. A host that asks for none
    // installs nothing. This slot is coordinator-wide and belongs to the
    // default estate, so it is installed here, once, and no mount touches it.
    if install_recall_settings {
        self::install_recall_settings(&config.registry);
    }

    // Open each mount into the default's coordinator, one by one, while
    // `config` still owns the registry (it moves into the transport below).
    // A mount that cannot be served is skipped with one stderr line, handed to
    // the installed skip reporter, and the loop goes on (R-301); a skip closes
    // no other mount and the serve's exit does not change. No host has started
    // yet, and a skipped mount never gets one or a marker.
    //
    // Served SQLite directories, canonical (`served_directory_key`), and served
    // estate files (`EstateFileKey`): the default's first, then each admitted
    // mount's. A mount naming a served directory (a second record or a symlink
    // onto the same directory), or whose own `estate.sqlite` is a served file (a
    // symlink or, on Unix, a hard link onto it), is skipped BEFORE its open, which would
    // otherwise open and write the files of an estate already being served
    // (`served_repeat`, which checks the directory first). A served file's key
    // is read after its open, when the file exists. A mount whose open failed
    // is not served, so neither its directory nor its file is entered and a
    // later mount naming them still gets its own open. A repeated estate UUID
    // in other files (a byte copy) is refused by the coordinator inside the
    // open, an open-failure skip.
    // Each key carries its served estate's UUID, which a repeat's skip report
    // names (`MountSkipReport::estate_uuid`).
    let default_id = config.registry.default.estate_id;
    let mut served_directories: Vec<(std::path::PathBuf, uuid::Uuid)> =
        default_directory.iter().map(|directory| (served_directory_key(directory), default_id)).collect();
    let mut served_files: Vec<(EstateFileKey, uuid::Uuid)> =
        default_database.iter().filter_map(|path| EstateFileKey::of(path)).map(|key| (key, default_id)).collect();
    let mut opened_mounts: Vec<OpenedMount> = Vec::new();
    for mount in mounts {
        let settings_directory = settings_directory_of(&mount.estate);
        let provenance = mount.provenance;
        let marker = mount.marker.as_ref().map(|marker| marker.path.clone());
        // Each skip site below prints one line and hands its report over.
        let skip = |message: &str, estate_uuid: Option<uuid::Uuid>, reason: MountSkipReason| {
            report_mount_skip(&MountSkipReport {
                line: mount_skip_line(&provenance, message),
                estate_uuid,
                marker: marker.clone(),
                reason,
            });
        };
        let (mount_directory, mount_database) = match &mount.estate {
            RuntimeEstate::Sqlite { record, .. } => (Some(record.directory.clone()), Some(record.database_path())),
            _ => (None, None),
        };
        if let Some((message, served_id, reason)) = served_repeat(
            mount_directory.as_deref(),
            mount_database.as_deref(),
            &served_directories,
            &served_files,
        ) {
            skip(&message, Some(served_id), reason);
            continue;
        }
        let host_config = super::mount_host_config::mount_host_config(
            &mount.estate,
            &moot_product_identity::settings::load(&settings_directory),
            settings_directory,
            mount.marker,
            now_ms,
        );
        let estate = match config.registry.open_mount(mount.estate) {
            Ok(estate) => estate,
            Err(message) => {
                skip(&message, None, MountSkipReason::OpenFailed);
                continue;
            }
        };
        if let Some(directory) = &mount_directory {
            served_directories.push((served_directory_key(directory), estate.estate_id));
        }
        if let Some(key) = mount_database.as_deref().and_then(EstateFileKey::of) {
            served_files.push((key, estate.estate_id));
        }
        opened_mounts.push(OpenedMount { estate, host_config });
    }

    // Where each encoder runs, one stderr line per encoder after activation
    // (the open above activated them). The text is GeniusLocusKit's
    // `encoder_placements` report. One set of lines per
    // estate served, the default first, then each mount.
    if let Ok(coord) = config.registry.coord.lock() {
        for handle in std::iter::once(&config.registry.default.handle)
            .chain(opened_mounts.iter().map(|mount| &mount.estate.handle))
        {
            for report in coord.encoder_placements(handle) {
                eprintln!("{}", report.serve_line(&handle.estate_uuid));
            }
        }
    }

    // DEVELOPER MODE: the recall signal log (config.json `signal_log`),
    // configured for both transports and whatever the posture, since it
    // mutates nothing in the estate. Absent from a shipping build (feature
    // `developer`).
    #[cfg(feature = "developer")]
    if let Some(path) = duty_settings.signal_log.clone() {
        if let Ok(coord) = config.registry.coord.lock() {
            coord.configure_signal_log(&config.registry.default.handle, Some(path.clone()), duty_settings.signal_log_run.clone());
        }
        eprintln!("{banner}: signal log → {path} (run {})", duty_settings.signal_log_run.as_deref().unwrap_or("-"));
    }

    let mut gov_stats_store: Option<Arc<observer_sink::StatsStore>> = None;
    let stats_store_path_opt = stats_store_path(http_mode && !is_transient, None);
    if let Some(ref stats_store_path) = stats_store_path_opt {
        match observer_sink::StatsStore::new(stats_store_path) {
            Ok(store) => {
                if let Err(e) = store.open() {
                    eprintln!("{banner}: stats store open failed: {e:?}; telemetry disabled");
                } else {
                    // Read the persisted monitoring flag to drive the Intellectus
                    // gate rather than forcing it on.
                    // The moot-mgr manager sets the flag to "1" when it is ready to
                    // receive data; the daemon respects the persisted value so a
                    // restart does not toggle the operator's monitoring setting.
                    // An opened store whose flag cannot be read is not wired, as
                    // Swift's `ResidentDaemon` skips its telemetry wiring: the
                    // failure is logged, no observer is installed and the governor
                    // gets no store, as on the open failure above.
                    match monitoring_flag_for_wiring(&store) {
                        Err(e) => {
                            eprintln!("{banner}: stats store monitoring read failed: {e}; telemetry disabled");
                        }
                        Ok(store_flag) => {
                            let dropbox_id =
                                format!("mootx01-rust-{}", config.registry.default.estate_id);
                            let store_arc = Arc::new(store);
                            gov_stats_store = Some(Arc::clone(&store_arc));
                            // The observer program: a bounded RecentWindowSink
                            // forwarding to the durable PersistenceStatsSink, so a single
                            // installed sink both retains the in-process recent window AND
                            // persists. The window proves emitted samples are not dead
                            // letters; the store is the durable record moot-mgr reads.
                            let persistence_sink: Arc<dyn intellectus_lib::StatsSink> = Arc::new(
                                observer_sink::PersistenceStatsSink::new(store_arc, dropbox_id),
                            );
                            let window = Arc::new(intellectus_lib::RecentWindowSink::new(
                                OBSERVER_WINDOW_CAPACITY,
                                Some(persistence_sink),
                            ));
                            intellectus_lib::Intellectus::install(window);
                            // Enable when EITHER ARIA_MCP_OBSERVER is truthy (operator
                            // opt-in) OR the persisted store flag is on (moot-mgr's
                            // broadcast signal).
                            let monitoring_on = observer_should_enable(store_flag);
                            intellectus_lib::Intellectus::set_enabled(monitoring_on);
                            eprintln!(
                                "{banner}: observer wired (stats store: {stats_store_path:?}, window: {OBSERVER_WINDOW_CAPACITY}, monitoring: {})",
                                if monitoring_on { "on" } else { "off" }
                            );
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("{banner}: stats store init failed: {e:?}; telemetry disabled");
            }
        }
    }

    if let Some(port) = http_port {
        let max_body = parse_max_body_bytes(banner);

        let http_stats_store = gov_stats_store.clone();
        let mut hosts: Vec<EstateHost> = Vec::with_capacity(1 + opened_mounts.len());
        let mut default_host_config = EstateHostConfig::from_settings(
            EstateHostOwnership::Caller,
            &duty_settings,
            Some(fact_settings_directory.clone()),
            now_ms,
        );
        default_host_config.stats_store = gov_stats_store.clone();
        default_host_config.launches_matrix_refresh = true;
        default_host_config.connection_secret = connection_secret;
        #[cfg_attr(not(feature = "test-seams"), allow(unused_mut))]
        let mut host = EstateHost::new(config.registry.default.clone(), default_host_config);
        #[cfg(feature = "test-seams")]
        super::serve_launch_probe::apply_serve_launch_probe(&mut host);
        hosts.push(host);
        for mount in opened_mounts {
            let mut mount_config = mount.host_config;
            mount_config.stats_store = gov_stats_store.clone();
            #[cfg_attr(not(feature = "test-seams"), allow(unused_mut))]
            let mut host = EstateHost::new(mount.estate, mount_config);
            #[cfg(feature = "test-seams")]
            super::serve_launch_probe::apply_serve_launch_probe(&mut host);
            hosts.push(host);
        }

        // Server-metrics task: emit transport counters via Intellectus every 30
        // seconds when monitoring is on. Only spawned when telemetry is wired;
        // "off is free" preserved.
        //
        // Metric namespace is fixed so dashboards see the same series regardless
        // of which vertical is running:
        //   server.rpc_count, server.connections, server.connections_hwm,
        //   server.4xx_count, server.5xx_count, server.shed_count,
        //   server.latency_ns_total, server.latency_fast/mid/slow_count
        // arch: arm64 in Rust targets Apple Silicon (macOS/iOS; the Rust binary
        // also runs on x86_64 Linux — kernel kind is "scalar" there).
        #[cfg(target_arch = "aarch64")]
        let kernel_kind = "simd";
        #[cfg(not(target_arch = "aarch64"))]
        let kernel_kind = "scalar";
        let proto_version = "2025-11-25";
        std::thread::spawn(move || {
            let interval = Duration::from_secs(30);
            loop {
                std::thread::sleep(interval);
                if !intellectus_lib::Intellectus::is_enabled() {
                    continue;
                }
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs_f64())
                    .unwrap_or(0.0);
                use std::sync::atomic::Ordering;
                let tags = std::collections::HashMap::from([(
                    "kit".to_string(),
                    "AriaResident".to_string(),
                )]);
                let emit = |name: &str, value: f64| {
                    intellectus_lib::Intellectus::report_sample(
                        intellectus_lib::StatSample::metric(
                            name.to_string(),
                            value,
                            tags.clone(),
                            now,
                        ),
                    );
                };
                emit(
                    "server.rpc_count",
                    GLOBAL_RPC_COUNTER.load(Ordering::Relaxed) as f64,
                );
                emit(
                    "server.connections",
                    GLOBAL_INFLIGHT_COUNTER.load(Ordering::Relaxed) as f64,
                );
                emit(
                    "server.connections_hwm",
                    GLOBAL_INFLIGHT_HWM.load(Ordering::Relaxed) as f64,
                );
                emit(
                    "server.4xx_count",
                    GLOBAL_4XX_COUNTER.load(Ordering::Relaxed) as f64,
                );
                emit(
                    "server.5xx_count",
                    GLOBAL_5XX_COUNTER.load(Ordering::Relaxed) as f64,
                );
                emit(
                    "server.shed_count",
                    GLOBAL_SHED_COUNTER.load(Ordering::Relaxed) as f64,
                );
                emit(
                    "server.latency_ns_total",
                    GLOBAL_LATENCY_NS_TOTAL.load(Ordering::Relaxed) as f64,
                );
                emit(
                    "server.latency_fast_count",
                    GLOBAL_LATENCY_FAST.load(Ordering::Relaxed) as f64,
                );
                emit(
                    "server.latency_mid_count",
                    GLOBAL_LATENCY_MID.load(Ordering::Relaxed) as f64,
                );
                emit(
                    "server.latency_slow_count",
                    GLOBAL_LATENCY_SLOW.load(Ordering::Relaxed) as f64,
                );
                // Protocol and kernel presence metrics.
                let mut ptags = tags.clone();
                ptags.insert("version".to_string(), proto_version.to_string());
                intellectus_lib::Intellectus::report_sample(intellectus_lib::StatSample::metric(
                    "server.proto_version".to_string(),
                    1.0,
                    ptags,
                    now,
                ));
                let mut ktags = tags.clone();
                ktags.insert("backend".to_string(), kernel_kind.to_string());
                intellectus_lib::Intellectus::report_sample(intellectus_lib::StatSample::metric(
                    "substrate.kernel.backend_selected".to_string(),
                    1.0,
                    ktags,
                    now,
                ));
            }
        });

        let listener = match bind_loopback(port) {
            Ok(l) => l,
            Err(e) => {
                eprintln!("{}", http_bind_failure_line(banner, port, &e));
                std::process::exit(1);
            }
        };
        // The roster the transport lists in `/api/admin/estates`, read before the
        // hosts move to the startup thread. Each status shares its host's duty
        // cell, so the listing shows every later start and stop.
        config.estate_hosts = hosts.iter().map(EstateHost::status).collect();
        // The one dispatcher: built after the roster is listed, since
        // `dispatcher_from_config` carries it to `/api/admin/estates`, and
        // with the monitoring control of the same stats store the transport
        // reads.
        let (dispatcher, closer) = dispatcher_hand_off::hand_off(
            config,
            monitoring_control_for(http_stats_store.as_ref()),
            on_dispatcher,
        );
        // Start the hosts on their own thread, the default first: a host's
        // start reads settings and may activate installed models, and the
        // transport must accept calls while that happens. The thread hands the
        // hosts back so this function stops them when the transport returns.
        let startup_banner = banner.to_owned();
        let startup = std::thread::spawn(move || {
            for host in hosts.iter_mut() {
                if let Err(message) = host.start() {
                    // A host that fails to start has already stopped itself
                    // (and, for a mount, closed its estate and removed its
                    // marker). The serve continues without it.
                    eprintln!("{startup_banner}: estate {} did not start: {message}", host.estate_id());
                }
            }
            hosts
        });
        let served = run_http_dispatcher(listener, max_body, dispatcher, http_stats_store);
        // The open lane has stopped: tell the hook's holder before any host
        // stops and before the failure exit below.
        closer.close();
        // Stop every mount's host, then the default's: the reverse of start.
        match startup.join() {
            Ok(mut hosts) => {
                for host in hosts.iter_mut().rev() {
                    let report = host.stop();
                    eprintln!("{banner}: estate {} {}", host.estate_id(), describe_stop(&report));
                }
            }
            Err(_) => eprintln!("{banner}: the estate host startup thread panicked; hosts were not stopped cleanly"),
        }
        if let Err(e) = served {
            eprintln!("{}", http_serve_failure_line(banner, port, &e));
            std::process::exit(1);
        }
        eprintln!("{banner}: HTTP transport stopped, exiting");
    } else {
        let stdin = std::io::stdin();
        let stdout = std::io::stdout();
        let mut stdout = stdout.lock();
        // stdio has no stats store, so no monitoring control.
        let (dispatcher, closer) = dispatcher_hand_off::hand_off(config, None, on_dispatcher);
        serve_stdio(stdin.lock(), &mut stdout, &dispatcher);
        closer.close();
        eprintln!("{banner}: stdin closed, exiting");
    }
}
