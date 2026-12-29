//! `run`: file, get and search a memory.

use serde_json::{Map, Value};

use crate::first_party_provider::call::Call;
use crate::first_party_provider::operations::{decode, CORE_CEILING};
use crate::sensitivity_grant_ledger::SensitivityGrantLedger;

pub(in crate::first_party_provider::operations) fn run(call: &Call<'_>, arguments: &Map<String, Value>) -> Result<Value, String> {
    use crate::v2::core_memory::{
        execute_file_memory_under, execute_memory_get_under, execute_memory_search_under,
        V2CeilingSource, V2CoreMemoryDependencies, V2FileMemoryRequest, V2MemoryGetRequest, V2MemorySearchRequest,
    };
    let registry = call.host.registry;
    let service = crate::v2::estate_memory::EstateV2MemoryService::new(registry, call.host.posture);
    let clock = crate::surface::FixedV2Clock(call.now_millis);
    // Never granted and never read on these paths: each passes its tier
    // explicitly below.
    let unused_ledger = SensitivityGrantLedger::new();
    let dependencies = V2CoreMemoryDependencies {
        service: &service,
        authorization: &crate::surface::SelectedV2Authorization,
        clock: &clock,
        reference_expansion_limits: call.host.reference_expansion_limits,
        sensitivity_ledger: &unused_ledger,
        surfaced_recall_ledger: &call.session.recall_ledger,
        caller_identity: *crate::first_party_provider::contract_identity::PROVIDER_NAME,
        meta: call.meta.clone(),
    };
    let result = match call.name {
        // The first-party call carries no grant. Filing files the tier the
        // call names, normal when it names none, and replies with the same
        // write confirmation as the public lane.
        "moot_file_memory" => execute_file_memory_under(
            decode(arguments, V2FileMemoryRequest::decode)?, &Value::Object(arguments.clone()), &dependencies, V2CeilingSource::Fixed(None)),
        "moot_memory_get" => execute_memory_get_under(decode(arguments, V2MemoryGetRequest::decode)?, &dependencies, V2CeilingSource::Fixed(Some(CORE_CEILING))),
        _ => execute_memory_search_under(decode(arguments, V2MemorySearchRequest::decode)?, &dependencies, V2CeilingSource::Fixed(Some(CORE_CEILING))),
    };
    result.map_err(|error| error.message)
}
