/// Maximum nesting depth for `SyncValueBox::Array` on both encode and decode.
///
/// WHY 3: LocusKit's actual usage is ≤2 (an array-of-scalars inside an
/// array-of-rows). 3 gives one level of headroom. Deeper nesting is either
/// adversarial inbound data or a local bug producing a hostile payload —
/// in both cases the record is rejected as a per-record conflict (Serialize
/// or Deserialize returns Err), never a crash or stack exhaustion.
/// Decode checks depth before visiting children rather than relying on a
/// deserializer recursion limit, which resets for each raw payload.
pub(super) const SYNC_VALUE_BOX_MAX_ARRAY_DEPTH: u8 = 3;
