//! Estate uuid classification at open and the v1 manifest defaults.
use super::*;

impl DrawerStoreCore {
    /// Read the manifest `estate_uuid` value and classify it as a fresh
    /// estate (`Absent`), a valid persisted identity (`Present`), or data
    /// corruption (`Err(CorruptStoredValue)`). The three outcomes are
    /// mutually exclusive and exhaustive:
    ///   • row missing / value missing / non-text → `Absent` (fresh).
    ///   • value present and parses as a UUID → `Present`.
    ///   • value present but does NOT parse → `Err(CorruptStoredValue {
    ///     table: "manifest", column: "estate_uuid", stored_text })`,
    ///     fail-loud, never a fabricated default.
    pub(super) fn classify_estate_uuid(&self) -> Result<EstateUuidState, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_MANIFEST,
                Some(&StoragePredicate::Eq(
                    Column::new(T_MANIFEST, "key"),
                    TypedValue::Text("estate_uuid".to_string()),
                )),
                &[],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        // Absent: no row, no value, or a non-text value. A fresh,
        // never-written estate — legitimate, assign a new identity.
        let raw = match rows.first().and_then(|r| r.get("value")) {
            Some(TypedValue::Text(s)) => s.clone(),
            _ => return Ok(EstateUuidState::Absent),
        };
        // Present: the value exists, so it MUST parse. A non-parseable
        // value is corruption — fail loud rather than mint a random UUID.
        match Uuid::parse_str(&raw) {
            Ok(uuid) => Ok(EstateUuidState::Present { uuid, raw_text: raw }),
            Err(_) => Err(LocusKitError::CorruptStoredValue {
                table: T_MANIFEST.to_string(),
                column: "estate_uuid".to_string(),
                stored_text: raw,
            }),
        }
    }

    /// Populate the v1 well-known manifest keys. Uses a presence check
    /// per key so the `estate_uuid` written on first open stays stable
    /// across every subsequent open. `federation_group_id` is
    /// intentionally absent (its absence means "not federated").
    /// `active_storage_mode` = "8" is L1 lossless page compression per
    /// the Q10a leaning.
    pub(super) fn populate_v1_manifest_defaults(&self, now: i64) -> Result<(), LocusKitError> {
        let timestamp = format_iso8601(now);
        let estate_uuid = Uuid::new_v4().to_string();

        let defaults: [(&str, String); 18] = [
            ("manifest_version", "1.0".to_string()),
            // Value 1.1. The shared-content cutover and the vector generations
            // changed the estate format after this value was set; the string was
            // not bumped for either.
            ("schema_version", "1.1".to_string()),
            ("estate_uuid", estate_uuid),
            ("estate_name", String::new()),
            ("owner_identifier", String::new()),
            ("lattice_citation", "UDC:2024+Wikidata:2024-Q3".to_string()),
            ("framework_profile", "unspecified_v0".to_string()),
            ("framework_profile_definition", "{}".to_string()),
            ("zoom_window_low", "0".to_string()),
            ("zoom_window_high", "99".to_string()),
            ("access_posture", "0".to_string()),
            ("provenance_defaults", "0".to_string()),
            ("active_storage_mode", "8".to_string()),
            ("tables_present", String::new()),
            ("created_at", timestamp.clone()),
            ("last_modified", timestamp),
            ("bitmap_layout_version", "v1.0".to_string()),
            ("provenance_bitmap_version", "v1.0".to_string()),
        ];

        let row_store = self.storage.row_store();
        for (key, value) in &defaults {
            // Insert-when-absent: a presence check first so the
            // estate_uuid written on first open is preserved. Plain
            // insert would surface a DuplicateKey on the second open.
            let existing = row_store
                .query(
                    T_MANIFEST,
                    Some(&StoragePredicate::Eq(
                        Column::new(T_MANIFEST, "key"),
                        TypedValue::Text((*key).to_string()),
                    )),
                    &[],
                    Some(1),
                    None,
                )
                .map_err(LocusKitError::Storage)?;
            if existing.is_empty() {
                let mut values = BTreeMap::new();
                values.insert("key".to_string(), TypedValue::Text((*key).to_string()));
                values.insert("value".to_string(), TypedValue::Text(value.clone()));
                row_store
                    .insert(T_MANIFEST, values)
                    .map_err(LocusKitError::Storage)?;
            }
        }
        Ok(())
    }
}
