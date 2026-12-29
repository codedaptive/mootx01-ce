// federation_durable_outbox_tests.rs
//
// Five durable _fed_outbox contracts.
//
// CONTRACT SUMMARY:
//   DUR-1: durability across engine reopen
//           Outbox entries written before disable() survive to the next enable()
//           and are delivered by the subsequent push().
//   DUR-2: push-failure-retains (throwing relay)
//           If relay.send_to returns Err, push() does NOT confirm (delete)
//           outbox entries — they remain for the next push cycle's retry.
//   DUR-3: coalescing — same (table, row_key) collapses to newest-HLC entry
//           Two writes to the same row produce one outbox entry (the newer one).
//   DUR-4: drain-on-enable — leftover entries visible after reload
//           enable() finds outbox entries that survived from the prior run and
//           logs them; entries are NOT auto-drained (host triggers push separately).
//   DUR-5: echo-still-suppressed-after-reload
//           Inbound sync records applied by B do not populate B's outbox even
//           after B is disabled and re-enabled (echo suppression via the
//           `ChangeOrigin::SyncApply` stamp set at write time).

mod support;
mod relays;
mod push_completion;
mod outbox_durability;
