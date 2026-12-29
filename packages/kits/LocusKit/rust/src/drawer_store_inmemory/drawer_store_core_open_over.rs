use super::*;

impl DrawerStoreCore {
    fn attach_side_declarations(storage: &dyn Storage, fresh: bool) -> Result<(), LocusKitError> {
        for (declaration, create_if_absent) in [
            (crate::fact_derivation_binding::FactDerivationBindingStore::schema_declaration(), false),
            (crate::fact_enumeration::FactCanonicalValueStore::schema_declaration(), false),
            (crate::recall_rating::recall_ratings_schema(), fresh),
        ] {
            let applied = storage
                .current_schema_version_for(&declaration.kit_id)
                .map_err(LocusKitError::Storage)?;
            if applied == declaration.version {
                storage
                    .open_existing(&declaration)
                    .map_err(LocusKitError::Storage)?;
            } else if applied == 0 && create_if_absent {
                storage.open(&declaration).map_err(LocusKitError::Storage)?;
            }
        }
        Ok(())
    }

    pub(crate) fn open_over(
        storage: Arc<dyn Storage>,
        now: i64,
        hlc: Option<HLCGenerator>,
        frozen: bool,
    ) -> Result<Self, LocusKitError> {
        let created = schema::open_current(storage.as_ref(), frozen)?;
        Self::attach_side_declarations(storage.as_ref(), created)?;
        let seed_vocab = crate::vocabulary::frozen().map_err(|e| {
            LocusKitError::InvalidContent(format!("LocusKit vocabulary failed to freeze: {:?}", e))
        })?;
        let mut store = DrawerStoreCore {
            storage,
            source_mutation_observer: Mutex::new(None),
            fact_derivation_acceptance_source: Mutex::new(None),
            hlc: Arc::new(Mutex::new(HLCGenerator::new(0))),
            vocabulary: seed_vocab,
            tunnel_vocabulary: crate::vocabulary::frozen_tunnel().map_err(|e| {
                LocusKitError::InvalidContent(format!("Tunnel vocabulary failed to freeze: {e:?}"))
            })?,
            estate_uuid: Uuid::nil(),
        };
        if !frozen {
            store.populate_v1_manifest_defaults(now)?;
        }
        let identity = store.classify_estate_uuid()?;
        if frozen && matches!(identity, EstateUuidState::Absent) {
            return Err(LocusKitError::DatabaseUnavailable(
                "frozen estate has no persisted identity".into(),
            ));
        }
        store.hlc = match (&identity, hlc) {
            (EstateUuidState::Present { raw_text, .. }, Some(g)) => crate::estate_clock::install(raw_text, g),
            (EstateUuidState::Present { raw_text, .. }, None) => {
                let clock = crate::estate_clock::shared(raw_text);
                crate::draw_audit_stamp::draw_audit_stamp(&clock, now)?;
                clock
            }
            (EstateUuidState::Absent, Some(g)) => Arc::new(Mutex::new(g)),
            (EstateUuidState::Absent, None) => {
                let mut gen = HLCGenerator::new(0);
                crate::stamp::stamp(&mut gen, now)?;
                Arc::new(Mutex::new(gen))
            }
        };
        store.vocabulary = crate::vocabulary::frozen().map_err(|e| {
            LocusKitError::InvalidContent(format!("LocusKit vocabulary failed to freeze: {:?}", e))
        })?;
        store.estate_uuid = match identity {
            EstateUuidState::Present { uuid, .. } => uuid,
            EstateUuidState::Absent => Uuid::new_v4(),
        };
        Ok(store)
    }
}
