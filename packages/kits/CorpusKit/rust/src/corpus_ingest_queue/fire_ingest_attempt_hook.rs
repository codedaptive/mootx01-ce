// fire_ingest_attempt_hook.rs: `fire_ingest_attempt_hook`, the unit-test preparation probe call.

use super::*;

/// Observe or refuse one source's chunk-stamping attempt in a unit-test drain.
#[cfg(test)]
pub(crate) fn fire_ingest_attempt_hook(source_id: &str) -> CorpusKitResult<()> {
    INGEST_ATTEMPT_HOOK.with(|hook| match hook.borrow().as_ref() {
        Some(hook) => hook(source_id),
        None => Ok(()),
    })
}
