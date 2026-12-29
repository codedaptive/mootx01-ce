//! The ids and the migrating operation sidecar the contract and
//! estate-lifecycle tests share.

pub const ESTATE: &str = "10000000-0000-0000-0000-000000000002";
pub const OP: &str = "20000000-0000-0000-0000-000000000001";
pub const PLAN: &str = "20000000-0000-0000-0000-000000000002";
pub const OPERATION: &str = r#"{"kind":"migrating","operationID":"20000000-0000-0000-0000-000000000001","planID":"20000000-0000-0000-0000-000000000002","completedUnits":4,"totalUnits":10,"estateID":"10000000-0000-0000-0000-000000000002","estateName":"Reconnect Test Estate","sourceVersion":"1.0","targetVersion":"1.1","resumable":true}"#;
