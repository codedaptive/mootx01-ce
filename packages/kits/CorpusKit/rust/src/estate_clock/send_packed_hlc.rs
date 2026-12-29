// send_packed_hlc.rs: `send_packed_hlc`, one stamp carried into the packed 16-bit logical range.

use crate::{error::{CorpusKitError, CorpusKitResult}, send_hlc::send_hlc};
use substrate_types::hlc::{HLCGenerator, HLC};

/// Largest logical count the packed `chunks.hlc` field holds (16 bits). The packed value
/// stays the de-duplication key, so a stamp never leaves this range.
const MAX_LOGICAL: i32 = 0xffff;

/// One stamp from a caller-owned generator, carried to `(physical + 1, 0)` unless its
/// logical count lies in `0..=MAX_LOGICAL`. A stamp leaves that range when its count is
/// above 0xffff, or negative because the caller-owned generator already held a negative
/// count. `CounterExhausted` is returned when the generator refuses at its own top,
/// `(i64::MAX, i32::MAX)`, or when the carry needs physical time past `i64::MAX`. The
/// generator advances only when a stamp is returned, so a refusal leaves it as it was
/// and a retry is refused the same way.
pub(crate) fn send_packed_hlc(generator: &mut HLCGenerator, now: i64) -> CorpusKitResult<HLC> {
    let mut next = generator.clone();
    let stamp = send_hlc(&mut next, now.max(0))?;
    if (0..=MAX_LOGICAL).contains(&stamp.logical_count) {
        *generator = next;
        return Ok(stamp);
    }
    // Packed HLC has only 16 logical bits, and a caller-owned generator may hold a
    // negative count. Carry before those bits alias.
    let physical = stamp.physical_time.checked_add(1).ok_or(CorpusKitError::CounterExhausted)?;
    *generator = HLCGenerator::with_state(stamp.node_id, physical, 0);
    Ok(HLC::new(physical, 0, stamp.node_id))
}
