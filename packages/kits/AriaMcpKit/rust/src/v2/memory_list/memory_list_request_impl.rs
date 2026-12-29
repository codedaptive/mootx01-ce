//! Decoding of `moot_memory_list` arguments, and the scope a request lists.

use uuid::Uuid;

use crate::v2::codec::{
    optional_integer, optional_string, optional_uuid, required_string, strict_object, V2DecodeResult,
    V2InvalidArgument,
};

use super::memory_list_scope::MemoryListScope;
use super::{MemoryListFilter, MemoryListRequest, MEMORY_LIST_DEFAULT_LIMIT, MEMORY_LIST_MAX_LIMIT};

impl MemoryListRequest {
    /// Decode through the shared codec in the order wing, room, filter, limit,
    /// cursor, estate_id, with domain wording; paths are JSONPath, as the codec
    /// writes them.
    pub fn decode(value: &serving_lib::JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["wing", "room", "filter", "limit", "cursor", "estate_id"])?;
        let wing = non_empty(required_string(object, "wing")?, "wing")?;
        let room = optional_string(object, "room")?.filter(|value| !value.is_empty()).map(str::to_owned);
        let filter = match optional_string(object, "filter")? {
            None => None,
            Some("missing_subject") => Some(MemoryListFilter::MissingSubject),
            Some("exportable") => Some(MemoryListFilter::Exportable),
            Some(_) => {
                return Err(V2InvalidArgument::new(
                    "$.filter",
                    "Argument 'filter' must be 'missing_subject' or 'exportable' when supplied.",
                )
                .allowed(["missing_subject".to_owned(), "exportable".to_owned()])
                .correction("use 'missing_subject' or 'exportable' as the filter value"))
            }
        };
        let limit = match optional_integer(object, "limit")? {
            None => MEMORY_LIST_DEFAULT_LIMIT,
            Some(raw) if (1..=MEMORY_LIST_MAX_LIMIT as i64).contains(&raw) => raw as usize,
            Some(_) => {
                return Err(V2InvalidArgument::new(
                    "$.limit",
                    format!("Argument 'limit' must be between 1 and {MEMORY_LIST_MAX_LIMIT}."),
                ))
            }
        };
        let cursor = optional_string(object, "cursor")?
            .map(|cursor| non_empty(cursor, "cursor"))
            .transpose()?;
        Ok(Self {
            estate_id: optional_uuid(object, "estate_id")?,
            wing,
            room,
            filter,
            limit,
            cursor,
        })
    }

    pub(super) fn scope(&self, estate_id: Uuid) -> MemoryListScope {
        MemoryListScope {
            estate_id,
            wing: self.wing.clone(),
            room: self.room.clone(),
            filter: self.filter,
        }
    }
}

/// A string argument that must not be empty; the path is the argument's JSONPath.
fn non_empty(value: &str, key: &str) -> V2DecodeResult<String> {
    if value.is_empty() {
        return Err(V2InvalidArgument::new(format!("$.{key}"), format!("Argument '{key}' must not be empty.")));
    }
    Ok(value.to_owned())
}
