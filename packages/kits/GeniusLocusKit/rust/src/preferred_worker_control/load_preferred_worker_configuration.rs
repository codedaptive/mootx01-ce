// preferred_worker_control/load_preferred_worker_configuration.rs — the reader of the locally accepted
// deployment catalog.

use super::PreferredWorkerConfiguration;

/// Reads a locally accepted deployment catalog. Advertisements cannot write it.
pub fn load_preferred_worker_configuration(directory:&std::path::Path)->Result<Option<PreferredWorkerConfiguration>,String> {
    let bytes=match std::fs::read(directory.join("qualified-workers.json")) {
        Ok(b)=>b,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(None),Err(e)=>return Err(e.to_string())};
    serde_json::from_slice(&bytes).map(Some).map_err(|e|e.to_string())
}
