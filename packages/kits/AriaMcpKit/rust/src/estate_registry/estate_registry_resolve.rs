//! `EstateRegistry`'s estate lookups: the handle UUID and the `estateID` resolvers.

use uuid::Uuid;

use super::{EstateRegistry, OpenEstate};

impl EstateRegistry {
    /// Return the store-manifest UUID (`EstateHandle.estate_uuid` as `uuid::Uuid`)
    /// for the registered estate keyed by `estate_id`. Returns `None` if the
    /// `estate_id` is not registered.
    ///
    /// This UUID is what the grant system uses for `grantee_estate_id`, and what
    /// `moot_federated_recall` accepts as `requester_estate_id`. Tests that need to
    /// issue grants or call federated tools call this to bridge between the
    /// registry's estate_id key and the coordinator's handle UUID.
    pub fn handle_uuid_for(&self, estate_id: Uuid) -> Option<Uuid> {
        self.extras.get(&estate_id).map(|oe| Uuid::from_bytes(oe.handle.estate_uuid))
    }

    /// Resolve the estate targeted by a tool call's `estateID` argument.
    ///
    /// Absent `estateID` → default estate. Present but malformed (not a UUID)
    /// → invalidParams. Present but unknown (UUID not registered) → invalidParams.
    ///
    /// This method is unrestricted — it allows targeting any registered estate.
    /// Use `resolve_direct` for tool dispatch where the caller may only target
    /// the default estate.
    pub fn resolve(
        &self,
        args: &std::collections::BTreeMap<String, serving_lib::JsonValue>,
        key: &str,
    ) -> Result<&OpenEstate, serving_lib::JSONRPCError> {
        use serving_lib::{JSONRPCError, JSONRPCErrorCode, JsonValue};
        let raw = match args.get(key) {
            None => return Ok(&self.default),
            Some(JsonValue::String(s)) => s.to_owned(),
            Some(_) => {
                return Err(JSONRPCError::new(
                    JSONRPCErrorCode::INVALID_PARAMS,
                    format!("{key} must be a UUID string; omit it to use the default estate"),
                ))
            }
        };
        let uuid = Uuid::parse_str(&raw).map_err(|_| {
            JSONRPCError::new(
                JSONRPCErrorCode::INVALID_PARAMS,
                format!("Malformed {key} (not a UUID): {raw}"),
            )
        })?;
        self.extras.get(&uuid).ok_or_else(|| {
            JSONRPCError::new(
                JSONRPCErrorCode::INVALID_PARAMS,
                format!("Unknown {key}: {raw}"),
            )
        })
    }

    /// Resolve the estate targeted by a tool call's `estateID` argument,
    /// restricted to the default estate only.
    ///
    /// Security gate: direct MCP tool calls may only target the default estate.
    /// Additional registered estates are addressable through
    /// `moot_federated_recall`, which enforces active, unexpired,
    /// scope-narrowing grants before any cross-estate read or write.
    /// Allowing `estateID` to target any registered estate would bypass that
    /// grant gate.
    ///
    /// - Absent `estateID` → default estate.
    /// - Present, malformed (not a UUID) → invalidParams.
    /// - Present, valid UUID, unknown (not registered) → invalidParams.
    /// - Present, valid UUID, registered but NOT the default → invalidParams
    ///   (security refusal).
    /// - Present, valid UUID, matches the default → returns the default estate.
    pub fn resolve_direct(
        &self,
        args: &std::collections::BTreeMap<String, serving_lib::JsonValue>,
    ) -> Result<&OpenEstate, serving_lib::JSONRPCError> {
        use serving_lib::{JSONRPCError, JSONRPCErrorCode, JsonValue};
        let raw = match args.get("estateID") {
            None => return Ok(&self.default),
            Some(JsonValue::String(s)) => s.to_owned(),
            Some(_) => {
                return Err(JSONRPCError::new(
                    JSONRPCErrorCode::INVALID_PARAMS,
                    "estateID must be a UUID string; omit it to use the default estate"
                        .to_string(),
                ))
            }
        };
        let uuid = Uuid::parse_str(&raw).map_err(|_| {
            JSONRPCError::new(
                JSONRPCErrorCode::INVALID_PARAMS,
                format!("Malformed estateID (not a UUID): {raw}"),
            )
        })?;
        // Verify the UUID is registered at all before the default check, so that
        // both unknown and non-default UUIDs produce a meaningful error.
        if !self.extras.contains_key(&uuid) && uuid != self.default.estate_id {
            return Err(JSONRPCError::new(
                JSONRPCErrorCode::INVALID_PARAMS,
                format!("Unknown estateID: {raw}"),
            ));
        }
        if uuid != self.default.estate_id {
            return Err(JSONRPCError::new(
                JSONRPCErrorCode::INVALID_PARAMS,
                "Direct estateID routing is limited to the default estate; \
                 use moot_federated_recall for grant-authorized cross-estate reads."
                    .to_string(),
            ));
        }
        Ok(&self.default)
    }
}
