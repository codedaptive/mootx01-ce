// Unit tests for `estate_admin`, one file per behaviour under tests/, sharing tests/support.rs.
// They stay in the lib (`cfg(test)`) because they reach the engine's private seams
// (`make_storage`, the `lifetime` field, `host_row_for_test`).

// The daemon stub the estates-route tests answer from. This file sits at
// src/estate_admin/tests.rs, so the path climbs two folders to the crate root.
#[allow(dead_code)]
#[path = "../../tests/common/daemon_stub.rs"]
mod test_daemon_stub;

mod bare_engine;
mod cached_read;
mod caching;
mod estate_destroy;
mod estates_route;
mod lifetime;
mod payload;
mod posture;
mod storage_sharing;
mod support;
