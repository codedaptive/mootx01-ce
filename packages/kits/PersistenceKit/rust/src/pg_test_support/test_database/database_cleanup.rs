//! The guard's background cleanup: database names, the dropper workers, DROP jobs and the dead-pid sweep.

use std::collections::HashMap;
use std::sync::{mpsc, Arc, Mutex, OnceLock};

/// `moot_test_<pid>_<random in simple form>`: the shape the dead-pid sweep
/// matches, with the creating pid as the third `_`-separated part.
pub(super) fn database_name(pid: u32, random: uuid::Uuid) -> String {
    format!("moot_test_{pid}_{}", random.simple())
}

pub(super) enum DatabaseCleanup {
    Drop { base_url: String, name: String, finished: Option<mpsc::Sender<()>> },
    Sweep { base_url: String },
}

pub(super) fn database_dropper(base_url: &str) -> &'static mpsc::Sender<DatabaseCleanup> {
    static DROPPER: OnceLock<mpsc::Sender<DatabaseCleanup>> = OnceLock::new();
    DROPPER.get_or_init(|| {
        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));
        // Bound concurrent drops and reuse one admin connection per worker.
        for _ in 0..8 {
            let receiver = Arc::clone(&receiver);
            let sender = sender.clone();
            std::thread::spawn(move || {
                let mut cached: Option<(String, postgres::Client)> = None;
                loop {
                    let work = receiver.lock().unwrap().recv();
                    match work {
                        Ok(DatabaseCleanup::Drop { base_url, name, finished }) => {
                            run_drop_job(&mut cached, base_url, name, finished);
                        }
                        Ok(DatabaseCleanup::Sweep { base_url }) => sweep_databases(&base_url, &sender),
                        Err(_) => return,
                    }
                }
            });
        }
        sender.send(DatabaseCleanup::Sweep { base_url: base_url.to_string() }).unwrap();
        sender
    })
}

pub(super) fn run_drop_job(
    cached: &mut Option<(String, postgres::Client)>,
    base_url: String,
    name: String,
    finished: Option<mpsc::Sender<()>>,
) {
    if cached.as_ref().is_some_and(|(url, _)| url != &base_url) {
        *cached = None;
    }
    if let Err(error) = match cached.take() {
        Some((_, admin)) => Ok(admin),
        None => postgres::Client::connect(&base_url, postgres::NoTls),
    }.and_then(|mut admin| {
        admin.batch_execute(&format!(
            "DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"
        ))?;
        *cached = Some((base_url, admin));
        Ok(())
    }) {
        eprintln!("PostgreSQL test database: could not drop {name}: {error:?}");
    }
    drop(finished);
}

/// Returns true only when a positive pid is absent (`ESRCH`), matching the
/// Swift sweep so live or unqueryable processes keep their databases.
#[cfg(unix)]
pub(super) fn pid_confirmed_dead(pid: i32) -> bool {
    // SAFETY: kill takes integer arguments; signal zero only probes the process.
    pid > 0
        && unsafe { libc::kill(pid, 0) } == -1
        && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
}

/// Returns false because process death cannot be confirmed without a Unix probe.
#[cfg(not(unix))]
pub(super) fn pid_confirmed_dead(_pid: i32) -> bool {
    false
}

fn sweep_databases(base_url: &str, sender: &mpsc::Sender<DatabaseCleanup>) {
    let sweep = || -> Result<(), postgres::Error> {
        let mut admin = postgres::Client::connect(base_url, postgres::NoTls)?;
        // "mootdrop": nextest processes must not multiply the same pending DROPs.
        // Keep this session lock until every queued sweep DROP has finished.
        if !admin.query_one("SELECT pg_try_advisory_lock($1)", &[&0x6d6f6f7464726f70_i64])?
            .get::<_, bool>(0)
        {
            return Ok(());
        }
        let names = admin.query(
            "SELECT datname::text FROM pg_database WHERE datname ~ '^moot_test_[0-9]+_[0-9a-f]+$'",
            &[],
        )?;
        let (done, finished) = mpsc::channel::<()>();
        let mut dead_pids = HashMap::new();
        for row in names {
            let name: String = row.get(0);
            let Ok(pid) = name.split('_').nth(2).unwrap().parse::<i32>() else { continue };
            if pid <= 0 || Some(pid) == i32::try_from(std::process::id()).ok() {
                continue;
            }
            // Cache each pid for this sweep: only ESRCH confirms death;
            // live or unqueryable pids are preserved.
            if !*dead_pids.entry(pid).or_insert_with(|| pid_confirmed_dead(pid)) {
                continue;
            }
            if sender.send(DatabaseCleanup::Drop {
                base_url: base_url.to_string(), name, finished: Some(done.clone()),
            }).is_err() {
                eprintln!("PostgreSQL test cleanup queue unavailable during sweep");
                return Ok(());
            }
        }
        drop(done);
        // No messages are sent: disconnection proves all sweep DROPs finished.
        let _ = finished.recv();
        Ok(())
    };
    if let Err(error) = sweep() {
        eprintln!("PostgreSQL test database: could not sweep: {error:?}");
    }
}
