// codechi:test zit
// A loader's error reaches the caller of load_registered_backend as its RuntimeFailure (MODELRUNTIMEKIT_SPEC § The compute ladder, § The model worker program).
use model_runtime_kit::{
    load_registered_backend, BackendRegistration, ModelHostError, ModelLoadState, RuntimeFailure,
};
use crate::descriptor_setup::descriptor;

#[test]
fn load_registered_backend_maps_loader_errors_to_runtime_failures() {
    for (name, error, expected) in [
        ("engine refused", ModelHostError::EngineRefused { model: "m".into(), reason: "r".into() },
            RuntimeFailure::ResourceDenied),
        ("named failure", ModelHostError::Failed("assetMismatch".into()), RuntimeFailure::AssetMismatch),
        ("not hosted", ModelHostError::NotHosted("package".into()), RuntimeFailure::UnsupportedPackage),
        ("unavailable", ModelHostError::Unavailable { model: "m".into(), state: ModelLoadState::Waiting, reason: None },
            RuntimeFailure::UnavailableBackend),
        ("unloaded", ModelHostError::Unloaded("package".into()), RuntimeFailure::UnavailableBackend),
    ] {
        let registrations = [BackendRegistration { name: "registered".into(), matches: Box::new(|_| true),
            load: Box::new(move |_, _| Err(error.clone())) }];
        let actual = load_registered_backend(&registrations, None, &descriptor(), None).map(|outcome| outcome.err());
        assert_eq!(actual, Some(Some(expected)), "{name}");
    }
}
