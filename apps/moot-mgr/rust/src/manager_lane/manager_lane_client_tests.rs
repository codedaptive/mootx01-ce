// `ManagerLaneClient` unit tests, split by behaviour. This file is loaded through `#[path]` from
// manager_lane/mod.rs, so it resolves child modules as a mod-rs file would (beside itself);
// each `#[path]` below names its piece under `manager_lane_client_tests/`.

#[path = "manager_lane_client_tests/support.rs"]
mod support;
#[path = "manager_lane_client_tests/fake_lane_tests.rs"]
mod fake_lane_tests;
#[path = "manager_lane_client_tests/held_credential_tests.rs"]
mod held_credential_tests;
#[path = "manager_lane_client_tests/scripted_exchange_tests.rs"]
mod scripted_exchange_tests;
#[path = "manager_lane_client_tests/setup_and_nfc_tests.rs"]
mod setup_and_nfc_tests;
#[path = "manager_lane_client_tests/token_refusal_tests.rs"]
mod token_refusal_tests;
