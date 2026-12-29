/// Exclusive production cap shared with Swift's `MootManager.MAX_PROXY_RESPONSE_BYTES`:
/// 10 MiB, counting body bytes only, never status or header bytes. Each port has
/// its own override seam (the `cap` parameter of `fetchARIAData(from:cap:session:)` in Swift,
/// `read_capped_response` here, which the unit tests call with other caps). Production
/// `get` always passes this value and degrades to `None` when the body reaches it.
pub(super) const MAX_PROXY_RESPONSE_BYTES: u64 = 10 * 1024 * 1024;
