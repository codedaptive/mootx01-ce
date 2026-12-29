use super::*;

impl FactDerivationBindingStore {
    pub fn schema_declaration() -> SchemaDeclaration {
        SchemaDeclaration::new("LocusKitFactDerivations", 1, vec![
            TableDeclaration::new("fact_derivation_bindings", vec![
                C::text("id"), C::text("result_id"), C::text("source_revision_digest"),
                C::text("work_key_digest"), C::int("content_kind")
            ], vec!["id".into()]),
        ]).with_indices(vec![
            IndexDeclaration::new("idx_fact_derivation_result", "fact_derivation_bindings", vec!["result_id".into()])
        ])
    }

    /// Probes the binding ledger, binding table, then registered estate format.
    ///
    /// Uses no acceptance source: branch three reads the GLK format ledger and,
    /// when registered, the format table. The source-taking overload delegates
    /// that branch to its source.
    pub fn has_protocol_schema(storage: &dyn Storage) -> Result<bool, LocusKitError> {
        Self::has_protocol_schema_with_acceptance_source(storage, None)
    }

    /// Whether this estate carries the binding protocol: the per-kit ledger
    /// for `LocusKitFactDerivations`, else the binding table in the catalog
    /// (composite hydration), else a registered estate format of 1.11 or later.
    /// A current-format estate with a missing binding table must fail its read.
    ///
    /// With a source, branch three comes from it instead of the GLK format
    /// ledger and table. With none, the probe reads the ledger and, when
    /// registered, the format table. Filters pass their source snapshot to this
    /// probe and use it for acceptance pointers.
    pub fn has_protocol_schema_with_acceptance_source(storage: &dyn Storage,
        source: Option<&dyn FactDerivationAcceptanceSource>) -> Result<bool, LocusKitError> {
        let version = storage.current_schema_version_for("LocusKitFactDerivations")
            .map_err(LocusKitError::Storage)?;
        if version > 0 { return Ok(true); }
        // Composite hydration installs component tables under its own schema
        // namespace, so a per-kit version of 0 does not mean the protocol is
        // absent: the backend catalog says whether the binding table is there,
        // which keeps transferred, unaccepted facts hidden. Only absence is
        // `false`; a failed lookup is returned, never read as "no protocol".
        if storage.table_exists("fact_derivation_bindings").map_err(LocusKitError::Storage)? {
            return Ok(true);
        }
        if let Some(source) = source {
            return source.carries_binding_protocol_by_estate_format();
        }
        if storage.current_schema_version_for("GLKEstateFormat").map_err(LocusKitError::Storage)? == 0 {
            return Ok(false);
        }
        let rows = storage.row_store().query("glk_estate_format",
            Some(&StoragePredicate::Eq(Column::new("glk_estate_format","id"),TypedValue::Text("estate-format".into()))),
            &[],Some(1),None).map_err(LocusKitError::Storage)?;
        let Some(row) = rows.first() else { return Err(LocusKitError::InvalidContent("registered estate format missing".into())); };
        let (Some(TypedValue::Int(major)),Some(TypedValue::Int(minor))) = (row.get("major"),row.get("minor")) else {
            return Err(LocusKitError::InvalidContent("registered estate format malformed".into()));
        };
        Ok(*major > 1 || (*major == 1 && *minor >= 11))
    }
}
