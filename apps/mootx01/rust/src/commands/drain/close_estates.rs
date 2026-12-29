//! commands/drain/close_estates.rs — `close_estates`, which closes every estate the
//! drain opened and names any write-ahead-log sidecar left behind.

use std::path::Path;

use aria_mcp::estate_registry::EstateRegistry;

use super::wal_sidecars;

/// Close every estate the registry opened. `EstateCoordinator::close` stops
/// each corpus's encode drain worker (joining it, which releases the queue
/// database) and drops the estate's storage; SQLite checkpoints a
/// write-ahead log into its database and removes the `-wal` / `-shm`
/// sidecars when the last connection to it closes. A sidecar still present
/// afterwards in `directory` means another process (a resident serve) holds
/// the estate open; it is named on stderr, because a stash refuses a
/// directory that still carries one.
pub(super) fn close_estates(reg: &EstateRegistry, directory: &Path) {
    match reg.coord.lock() {
        Ok(mut coord) => {
            for handle in coord.handles() {
                if let Err(error) = coord.close(&handle) {
                    eprintln!("mootx01 drain warning: estate close failed: {error}");
                }
            }
        }
        Err(error) => eprintln!("mootx01 drain warning: estate close skipped — coordinator lock poisoned: {error}"),
    }
    let left = wal_sidecars(directory);
    if !left.is_empty() {
        eprintln!(
            "mootx01 drain warning: {} still present after close — another process holds the estate open",
            left.join(" ")
        );
    }
}
