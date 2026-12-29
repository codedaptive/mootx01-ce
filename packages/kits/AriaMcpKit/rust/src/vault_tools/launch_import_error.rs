//! `LaunchImportError`: why `launch_import` produced no job.

use serving_lib::JSONRPCError;
use vault_kit::VaultKitError;

/// Why `launch_import` produced no job. `Refused` is a refusal before the
/// bridge ran (an estate that does not resolve or an unknown mode), already
/// shaped as a JSON-RPC error. `Bridge` is the VaultKit bridge's own failure,
/// kept typed so a caller can read its storage class; `step` names the bridge
/// call that failed.
#[derive(Debug)]
pub enum LaunchImportError {
    Refused(JSONRPCError),
    Bridge { step: &'static str, failure: VaultKitError },
}
