use crate::{ModelRuntimeManager,RuntimeFailure};
use std::path::Path;
pub const RUNTIME_MEMORY_PREFERENCE_KEY:&str="runtime_memory_budget_bytes";
pub const RUNTIME_MEMORY_PREFERENCE_FILE:&str="runtime-memory-budget.json";
/// Reads the saved runtime memory budget, in bytes, from `directory/runtime-memory-budget.json`.
/// The file holds one JSON integer literal within `i64`, with surrounding JSON whitespace allowed.
/// A missing file returns `Ok(None)`. Every other read or parse failure, or a value of zero or less, returns `Err(RuntimeFailure::ResourceDenied)`.
pub fn read_memory_preference(directory:&Path)->Result<Option<i64>,RuntimeFailure> {
    let file=directory.join(RUNTIME_MEMORY_PREFERENCE_FILE);
    let bytes=match std::fs::read(file) {Ok(bytes)=>bytes,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(None),Err(_)=>return Err(RuntimeFailure::ResourceDenied)};
    let value=serde_json::from_slice::<i64>(&bytes).map_err(|_|RuntimeFailure::ResourceDenied)?;
    if value<=0 {return Err(RuntimeFailure::ResourceDenied);} Ok(Some(value))
}
/// Saves `bytes`, the memory budget in bytes, to `directory/runtime-memory-budget.json`; `bytes` must be greater than zero.
/// Creates `directory` if needed, writes the value as bare decimal digits with no trailing newline (the bytes Swift writes) to a uniquely
/// named temporary file (mode 0o600 on unix), then renames it over the target.
/// Any failure returns `Err(RuntimeFailure::ResourceDenied)`. Once the temporary name is chosen after `create_dir_all` succeeds,
/// any open, write or rename failure triggers best-effort deletion of the temporary file; any error from that cleanup is ignored.
pub fn write_memory_preference(directory:&Path,bytes:i64)->Result<(),RuntimeFailure> {
    if bytes<=0 {return Err(RuntimeFailure::ResourceDenied);}
    std::fs::create_dir_all(directory).map_err(|_|RuntimeFailure::ResourceDenied)?;
    let temporary=directory.join(format!(".runtime-memory-{}.json",uuid::Uuid::new_v4()));
    let result=(|| {
        use std::io::Write;
        let mut options=std::fs::OpenOptions::new(); options.write(true).create_new(true);
        #[cfg(unix)] {use std::os::unix::fs::OpenOptionsExt;options.mode(0o600);}
        let mut file=options.open(&temporary).map_err(|_|RuntimeFailure::ResourceDenied)?;
        write!(file,"{bytes}").map_err(|_|RuntimeFailure::ResourceDenied)?;
        std::fs::rename(&temporary,directory.join(RUNTIME_MEMORY_PREFERENCE_FILE)).map_err(|_|RuntimeFailure::ResourceDenied)
    })();
    if result.is_err() {let _=std::fs::remove_file(&temporary);} result
}
/// Applies the saved budget in `directory` to `manager` through `set_memory_budget`; returns `Ok(())` and changes nothing when no preference file exists.
/// An unreadable, invalid or nonpositive preference returns the `ResourceDenied` from `read_memory_preference`. A positive value below the bytes already accounted returns `set_memory_budget`'s `ResourceDenied` unchanged.
pub fn apply_memory_preference(directory:&Path,manager:&ModelRuntimeManager)->Result<(),RuntimeFailure> {
    if let Some(bytes)=read_memory_preference(directory)? {manager.set_memory_budget(bytes)?;} Ok(())
}
