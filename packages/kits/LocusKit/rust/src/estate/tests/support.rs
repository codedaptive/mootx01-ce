// Test support for estate::tests: the FakeStore fake and shared helpers; test code,
// held to the 300-line test limit.

use crate::container_fingerprint_store::RoomLevelEntry;
use crate::drawer::Drawer;
use crate::drawer_store::DrawerStore;
use crate::error::LocusKitError;
use crate::estate_types::RowID;
use crate::manifest::{ManifestKey, ManifestValues};
use std::sync::Mutex;

/// Test fake: an in-memory `DrawerStore` that holds a fixed manifest and a
/// mutable set_meta override map. Exists only in the estate tests (`estate::tests::FakeStore`). The
/// production in-memory store is `InMemoryDrawerStore`.
pub(crate) struct FakeStore {
    base_manifest: ManifestValues,
    overrides: Mutex<std::collections::BTreeMap<String, String>>,
    pub(super) fail_read: bool,
    /// When set, `set_meta` refuses: a manifest-write failure seam for the
    /// identity gates. Atomic so a shared `Arc<FakeStore>` can flip it
    /// between opens.
    fail_set_meta: std::sync::atomic::AtomicBool,
}

impl FakeStore {
    pub(crate) fn new(layout: &str, uuid_str: &str) -> Self {
        Self {
            base_manifest: ManifestValues {
                manifest_version: "1".to_string(),
                schema_version: "1".to_string(),
                estate_uuid: uuid_str.to_string(),
                estate_name: "test-estate".to_string(),
                owner_identifier: "".to_string(),
                lattice_citation: "UDC-2.0-2020".to_string(),
                framework_profile: "default".to_string(),
                framework_profile_definition: "{}".to_string(),
                zoom_window_low: -3,
                zoom_window_high: 3,
                access_posture: 0,
                provenance_defaults: 0,
                active_storage_mode: 1,
                tables_present: "drawers".to_string(),
                created_at: 1_700_000_000,
                last_modified: 1_700_000_000,
                bitmap_layout_version: layout.to_string(),
                provenance_bitmap_version: "v1".to_string(),
                federation_group_id: None,
                mining_patterns_hash: None,
                tiny_model_id: None,
                tiny_model_training_corpus_size: None,
                operational_bitmap_layouts: None,
                ed25519_public_key: None,
                ed25519_private_key_wrapped: None,
            },
            overrides: Mutex::new(Default::default()),
            fail_read: false,
            fail_set_meta: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// Arm or disarm the `set_meta` refusal (see `fail_set_meta`).
    pub(crate) fn set_fail_set_meta(&self, fail: bool) {
        self.fail_set_meta
            .store(fail, std::sync::atomic::Ordering::SeqCst);
    }
}

impl DrawerStore for FakeStore {
    fn read_manifest(&self) -> Result<ManifestValues, LocusKitError> {
        if self.fail_read {
            return Err(LocusKitError::DatabaseUnavailable("disk full".to_string()));
        }
        let mut m = self.base_manifest.clone();
        let lock = self.overrides.lock().unwrap();
        if let Some(v) = lock.get(ManifestKey::OwnerIdentifier.as_str()) {
            m.owner_identifier = v.clone();
        }
        if let Some(v) = lock.get(ManifestKey::EstateName.as_str()) {
            m.estate_name = v.clone();
        }
        if let Some(v) = lock.get(ManifestKey::Ed25519PublicKey.as_str()) {
            m.ed25519_public_key = Some(v.clone());
        }
        if let Some(v) = lock.get(ManifestKey::Ed25519PrivateKeyWrapped.as_str()) {
            m.ed25519_private_key_wrapped = Some(v.clone());
        }
        Ok(m)
    }

    fn set_meta(&self, key: &str, value: &str) -> Result<(), LocusKitError> {
        if self.fail_set_meta.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(LocusKitError::DatabaseUnavailable(
                "manifest write refused".to_string(),
            ));
        }
        self.overrides
            .lock()
            .unwrap()
            .insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn drawer_ids(&self) -> Result<Vec<RowID>, LocusKitError> {
        Ok(Vec::new())
    }

    // `all_drawers` and `room_level_fingerprints` carry NO trait default
    // (compile-enforced, per the SDK ruling), so every store, including this
    // minimal manifest-only fake, must implement them. The fake holds no
    // drawers and no container aggregate, so both return empty.
    fn all_drawers(&self) -> Result<Vec<Drawer>, LocusKitError> {
        Ok(Vec::new())
    }

    fn room_level_fingerprints(&self) -> Result<Vec<RoomLevelEntry>, LocusKitError> {
        Ok(Vec::new())
    }
}

/// Helper: assert a result is DatabaseUnavailable and that the message
/// names the expected method. Parameterized over any T.
pub(super) fn assert_fail_loud<T: std::fmt::Debug>(
    result: Result<T, LocusKitError>,
    method: &str,
) {
    let err = result.unwrap_err_or_else_panic(
        &format!("expected DatabaseUnavailable for {method}, got Ok"),
    );
    match &err {
        LocusKitError::DatabaseUnavailable(msg) => {
            assert!(
                msg.contains(method),
                "error for {method} should name the method; got: {msg}"
            );
        }
        other => panic!("expected DatabaseUnavailable for {method}, got {:?}", other),
    }
}

// Extend Result<T,E> with an inline unwrap-or-panic to avoid
// unwrap_err() being the only option (it panics but we want a
// custom message).
trait UnwrapErrOrPanic<T, E> {
    fn unwrap_err_or_else_panic(self, msg: &str) -> E;
}
impl<T: std::fmt::Debug, E> UnwrapErrOrPanic<T, E> for Result<T, E> {
    fn unwrap_err_or_else_panic(self, msg: &str) -> E {
        match self {
            Err(e) => e,
            Ok(v) => panic!("{msg}: got Ok({v:?})"),
        }
    }
}

pub(super) fn manifest_template() -> ManifestValues {
    ManifestValues {
        manifest_version: "1".to_string(),
        schema_version: "1".to_string(),
        estate_uuid: "22222222-2222-2222-2222-222222222222".to_string(),
        estate_name: "".to_string(),
        owner_identifier: "".to_string(),
        lattice_citation: "UDC-2.0-2020".to_string(),
        framework_profile: "default".to_string(),
        framework_profile_definition: "{}".to_string(),
        zoom_window_low: -3,
        zoom_window_high: 3,
        access_posture: 0,
        provenance_defaults: 0,
        active_storage_mode: 1,
        tables_present: "drawers".to_string(),
        created_at: 1_700_000_000,
        last_modified: 1_700_000_000,
        bitmap_layout_version: "v1.0".to_string(),
        provenance_bitmap_version: "v1".to_string(),
        federation_group_id: None,
        mining_patterns_hash: None,
        tiny_model_id: None,
        tiny_model_training_corpus_size: None,
        operational_bitmap_layouts: None,
        ed25519_public_key: None,
        ed25519_private_key_wrapped: None,
    }
}
