//! `EstateCoordinator::provision`: Provision a new estate: create, open, wire sub-stores, and
//! record kind metadata.
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    /// Provision a new estate: create, open, wire sub-stores, and record kind metadata.
    ///
    /// Steps:
    ///   1. Validates `params` (non-empty name, valid zoom window).
    ///   2. Writes the kind-prefixed `framework_profile` and zoom window into the
    ///      DrawerStore manifest via `set_meta` before `Estate::create`.
    ///   3. Calls `Estate::create` to seed the estate with `estate_name` and the
    ///      already-written manifest fields.
    ///   4. Calls `self.open` to admit the estate and set mount state to `Mounted`.
    ///   5. Wires sub-stores by kind through `wire_substores`:
    ///        - `Glk`        → `CorpusContentEngine::open` (attached) on `corpus_storage`'s
    ///                          storage (or `storage` when `corpus_storage` is `None`); the
    ///                          engine and its shared VectorStore (the storage's one
    ///                          `VectorStore::shared_for` store) are registered with
    ///                          the handle, and the GLK composite schema is applied.
    ///        - `CorpusOnly` → `CorpusContentEngine::open` on the corpus storage; no
    ///                          VectorStore is registered.
    ///        - `LocusOnly`  → no sub-store wiring.
    ///
    /// Trait impedance resolution: `DrawerStore` (LocusKit's trait) and
    /// `persistence_kit::Storage` (SynapseKit/CorpusKit's trait) are distinct. The
    /// caller supplies both the `Arc<dyn DrawerStore>` for the estate and an
    /// `Arc<dyn Storage>` for sub-store construction.
    /// Concretely the same `InMemoryStorage` can back both — the caller wraps it
    /// as `InMemoryDrawerStore` (which implements `DrawerStore`) and passes the
    /// raw `Arc<dyn Storage>` handle as `storage`.
    ///
    /// If sub-store wiring fails, the estate is closed (no half-wired zombie in
    /// the registry) and `UnderlyingEstateFailure` is returned.
    ///
    /// Creation only (S-234 R-3, S-195). Before any write, the source must be new
    /// and a distinct backing store new or stamped current; anything else is
    /// refused with `UnderlyingEstateFailure` and writes nothing. Re-provisioning
    /// a store that already holds an estate is refused that way;
    /// `DuplicateEstate` is left for a genuine UUID clash with an estate already
    /// open in this registry.
    ///
    /// - `new_database`:    The classifier's proof that the source database was
    ///                      new before `store` was built on it
    ///                      (`estate_database_classifier::classify` on a
    ///                      PostgreSQL or InMemory storage, or `sqlite_file` on
    ///                      a SQLite path). Building the
    ///                      store creates the PersistenceKit ledger, so provision
    ///                      cannot read the fact itself. At entry, in order:
    ///                      the source's stamp is read again and a stamped
    ///                      source is refused; a `store` whose `storage()` is
    ///                      `None` is refused, since the token cannot be matched
    ///                      to it; a token not minted for the source's database
    ///                      (`NewEstateDatabase::is_for` on `store.storage()`)
    ///                      is refused. Each refusal is `UnderlyingEstateFailure`
    ///                      and comes before any write.
    /// - `store`:           DrawerStore for the LocusKit estate (owns the manifest).
    /// - `storage`:         Fallback backing when `corpus_storage` is `None`.
    ///                      Used for Corpus + VectorStore on kinds with sub-stores;
    ///                      even for `LocusOnly`, it undergoes format/schema admission
    ///                      and may receive fresh schemas and a format stamp.
    /// - `corpus_storage`:  Optional separate backing for Corpus + VectorStore.
    ///                      When `None`, `storage` is used for all sub-stores. A
    ///                      backing storage that is not the store's own storage
    ///                      (`Arc::ptr_eq`) is admitted at entry by
    ///                      `admit_backing`: with a token it must be new and
    ///                      the token minted for it; without one it must be
    ///                      stamped current, or classify as new (PostgreSQL and
    ///                      InMemory only). A backing that is the store's own
    ///                      storage is covered by `new_database`; its token is
    ///                      not read.
    /// - `embedding_models`: The recall ensemble passed to `CorpusContentEngine::open`.
    ///                       Production callers pass
    ///                       `corpus_kit_providers::default_ensemble()` (the
    ///                       canonical default: Random Indexing; LSA is wing-scoped).
    ///                       Rust has no default arguments, so the caller supplies
    ///                       the Vec explicitly; the app layer owns the default. A
    ///                       single-element `vec![EmbeddingModelConfig::Deterministic]`
    ///                       selects one signal (used by focused lifecycle tests).
    ///                       Must be non-empty.
    pub fn provision(
        &mut self,
        new_database: crate::estate_database_classifier::NewEstateDatabase,
        store: Arc<dyn DrawerStore>,
        storage: Arc<dyn Storage>,
        corpus_storage: Option<EstateBackingStorage>,
        owner: OwnerCredentials,
        params: EstateProvisionParams,
        embedding_models: Vec<EmbeddingModelConfig>,
    ) -> Result<EstateHandle, GeniusLocusKitError> {
        // Validate params before touching storage.
        if params.estate_name.is_empty() {
            return Err(GeniusLocusKitError::InvalidManifest {
                key: "estate_name".to_string(),
                detail: "estate name must not be empty".to_string(),
            });
        }
        if params.zoom_window_low > params.zoom_window_high {
            return Err(GeniusLocusKitError::InvalidManifest {
                key: "zoom_window".to_string(),
                detail: format!(
                    "zoom_window_low ({}) must be <= zoom_window_high ({})",
                    params.zoom_window_low, params.zoom_window_high
                ),
            });
        }

        // Step 0: provisioning is creation only (S-234 R-3). Every read here comes
        // before the first write (`set_meta` below), so a refusal writes
        // nothing to either storage.
        // - The source: `admit_new_source` reads its stamp, then refuses a
        //   store with no storage and a token minted for another database.
        // - A backing store that is not the source's storage was not covered
        //   by the source token: `admit_backing` decides whether it is new
        //   or stamped current.
        let entry_source_storage = Self::admit_new_source(&new_database, store.as_ref())?;
        let (backing_storage, backing_token) = match corpus_storage {
            Some(EstateBackingStorage { storage: backing, new_database }) => (backing, new_database),
            None => (Arc::clone(&storage), None),
        };
        let backing_is_new = Self::admit_backing(&entry_source_storage, &backing_storage, backing_token.as_ref())?;

        let stored_profile = format!("{}:{}", params.kind.raw_value(), params.framework_profile);
        store
            .set_meta(locus_kit::manifest::ManifestKey::FrameworkProfile.as_str(), &stored_profile)
            .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                reason: format!("set_meta framework_profile failed: {e}"),
            })?;
        if params.zoom_window_low != 0 || params.zoom_window_high != 0 {
            store
                .set_meta(
                    locus_kit::manifest::ManifestKey::ZoomWindowLow.as_str(),
                    &params.zoom_window_low.to_string(),
                )
                .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("set_meta zoom_window_low failed: {e}"),
                })?;
            store
                .set_meta(
                    locus_kit::manifest::ManifestKey::ZoomWindowHigh.as_str(),
                    &params.zoom_window_high.to_string(),
                )
                .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("set_meta zoom_window_high failed: {e}"),
                })?;
        }

        let initial_values = locus_kit::manifest::ManifestValues {
            manifest_version: "v1".to_string(),
            schema_version: "v1".to_string(),
            estate_uuid: uuid::Uuid::new_v4().to_string(),
            estate_name: params.estate_name.clone(),
            owner_identifier: owner.owner_identifier.clone(),
            lattice_citation: "udc".to_string(),
            framework_profile: stored_profile.clone(),
            framework_profile_definition: "{}".to_string(),
            zoom_window_low: params.zoom_window_low,
            zoom_window_high: params.zoom_window_high,
            access_posture: 0,
            provenance_defaults: 0,
            active_storage_mode: params.sync_mode.to_storage_mode(),
            tables_present: String::new(),
            created_at: 0,
            last_modified: 0,
            bitmap_layout_version: "v1".to_string(),
            provenance_bitmap_version: "v1.0".to_string(),
            federation_group_id: None,
            mining_patterns_hash: None,
            tiny_model_id: None,
            tiny_model_training_corpus_size: None,
            operational_bitmap_layouts: None,
            ed25519_public_key: None,
            ed25519_private_key_wrapped: None,
        };
        Estate::create(store.clone(), owner.clone(), Some(&initial_values))
            .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                reason: format!("Estate::create failed: {e}"),
            })?;

        let posture = match params.lifetime {
            EstateLifetime::Ephemeral => IdentityPosture::FederatingWithStore(
                Arc::new(InMemoryEstateIdentityKeyStore::new()),
            ),
            EstateLifetime::Durable => IdentityPosture::Federating {
                identity_folder: self.identity_folder.clone(),
            },
        };
        let handle = self.open_with_identity_posture(
            store,
            owner,
            params.zoom_window_low,
            params.zoom_window_high,
            posture,
            false,
        )?;

        let source_storage = self.storages.get(&handle).cloned().ok_or(
            GeniusLocusKitError::EstateNotOpen { estate_uuid: handle.estate_uuid })?;
        let admission = (|| -> Result<(), GeniusLocusKitError> {
            let worker_schema=crate::preferred_worker::PreferredWorkerStore::schema_declaration();
            if backing_is_new {
                backing_storage.open(&worker_schema).map_err(|e|GeniusLocusKitError::UnderlyingEstateFailure {reason:format!("fresh backing preferred worker schema: {e}")})?;
            } else {
                backing_storage.open_existing(&worker_schema).map_err(|e|GeniusLocusKitError::UnderlyingEstateFailure {reason:format!("current backing preferred worker schema: {e}")})?;
            }
            source_storage.open(&crate::estate_preference_table::EstatePreferenceTable::schema_declaration())
                .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {reason: format!("fresh source preferences schema: {e}")})?;
            crate::estate_preference_table::EstatePreferenceTable::new(Arc::clone(&source_storage)).mark_settings_imported(0)
                .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {reason: format!("fresh source preferences marker: {e}")})?;
            source_storage.open(&worker_schema).map_err(|e|GeniusLocusKitError::UnderlyingEstateFailure {reason:format!("fresh source preferred worker schema: {e}")})?;
            source_storage.open(&crate::derivations::DerivationStore::schema_declaration())
                .map_err(|error| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("fresh source derivation layout failed: {error}"),
                })?;
            source_storage.open(&locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration())
                .map_err(|error| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("fresh source fact binding layout failed: {error}"),
                })?;
            source_storage.open(&corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration())
                .map_err(|error| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("fresh source wing lexicon layout failed: {error}"),
                })?;
            source_storage.open(&locus_kit::fact_enumeration::FactCanonicalValueStore::schema_declaration())
                .map_err(|error| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("fresh source canonical facts layout failed: {error}"),
                })?;
            if params.kind == EstateKind::Glk && backing_is_new {
                if Arc::ptr_eq(&source_storage, &backing_storage) {
                    crate::hydration::open_estate_layout(backing_storage.as_ref())
                } else {
                    crate::hydration::open_backing_layout(backing_storage.as_ref())
                }
                .map_err(|error| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("fresh estate layout failed: {error}"),
                })?;
            }
            if !Arc::ptr_eq(&source_storage, &backing_storage) && params.kind != EstateKind::Glk {
                if backing_is_new {
                    backing_storage.open(&corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration())
                        .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure { reason: format!("fresh backing wing lexicon layout failed: {e}") })?;
                    backing_storage.open(&locus_kit::fact_enumeration::FactCanonicalValueStore::schema_declaration())
                        .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure { reason: format!("fresh backing canonical facts layout failed: {e}") })?;
                } else {
                    for schema in [corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration(),
                        locus_kit::fact_enumeration::FactCanonicalValueStore::schema_declaration()] {
                        backing_storage.open_existing(&schema).map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                            reason: format!("current backing schema {}: {e}", schema.kit_id),
                        })?;
                    }
                }
            }
            Ok(())
        })();
        if let Err(error) = admission { let _ = self.close(&handle); return Err(error); }

        if params.kind != EstateKind::LocusOnly {
            if let Err(e) = self.provision_default_encoder_if_absent(&handle) {
                let _ = self.close(&handle);
                return Err(GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("default encoder provisioning failed: {e}"),
                });
            }
        }

        let stamping = (|| -> Result<(), GeniusLocusKitError> {
            crate::estate_format::EstateFormatStore::new(Arc::clone(&source_storage))
                .stamp(crate::estate_format::EstateFormatVersion::CURRENT, 0)
                .map_err(|error| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("source format stamp failed: {error}"),
                })?;
            if backing_is_new && !Arc::ptr_eq(&source_storage, &backing_storage) {
                crate::estate_format::EstateFormatStore::new(Arc::clone(&backing_storage))
                    .stamp(crate::estate_format::EstateFormatVersion::CURRENT, 0)
                    .map_err(|error| GeniusLocusKitError::UnderlyingEstateFailure {
                        reason: format!("backing format stamp failed: {error}"),
                    })?;
            }
            Ok(())
        })();
        if let Err(error) = stamping { let _ = self.close(&handle); return Err(error); }

        if let Err(e) = self.wire_substores(
            &handle,
            params.kind,
            Arc::clone(&backing_storage),
            embedding_models,
            0,
        ) {
            let _ = self.close(&handle);
            return Err(e);
        }


        {
            let seed_now: i64 = self
                .estate_for(&handle)?
                .manifest()
                .map(|m| m.created_at)
                .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("manifest read before wing seeding failed: {e}"),
                })?;
            if let Err(e) = self.seed_default_wings(&handle, seed_now) {
                let _ = self.close(&handle);
                return Err(e);
            }
        }

        // Telemetry: emit provision metric after successful wiring.
        // Emitted only on the success path — wiring failures return early above.
        // Off-path: single AtomicBool::load + branch, zero allocation.
        let estate_id_str = uuid_to_str(&handle.estate_uuid);
        glk_emit!(metric_names::PROVISION, 1.0, {
            let mut tags = HashMap::new();
            tags.insert("estate_id".to_string(), estate_id_str);
            tags.insert("kind".to_string(), params.kind.raw_value().to_string());
            tags
        });

        Ok(handle)
    }
}
