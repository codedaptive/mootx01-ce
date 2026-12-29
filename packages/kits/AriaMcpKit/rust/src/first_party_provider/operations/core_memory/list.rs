//! `list`: one page of the memory list.

use serde_json::{Map, Value};

use crate::first_party_provider::call::Call;
use crate::first_party_provider::operations::decode;

pub(in crate::first_party_provider::operations) fn list(call: &Call<'_>, arguments: &Map<String, Value>) -> Result<Value, String> {
    let request = decode(arguments, crate::v2::memory_list::MemoryListRequest::decode)?;
    crate::surface::execute_memory_list(request, call.host.registry, &call.session.cursors, &call.meta, call.now_millis)
        .map_err(|error| error.message)
}
