use std::sync::Arc;

use fact_extraction_kit::contract::{FactExtractionError, FactExtractorModelSpec};

use super::support::{open, spec, FakeExtractor};

/// `model_id@model_version` becomes every fact envelope's `packageId`, so a
/// non-ASCII model id is refused at activation, naming the setting. Swift twin:
/// `DerivationWriteTimeASCIITests.nonASCIIPackageIDsAreRefusedAtActivation`.
#[test]
fn non_ascii_extractor_package_id_is_refused_at_activation() {
    let (mut coordinator, handle, _store) = open();
    let mut model = spec();
    model.model_id = "mod\u{e8}le".into();
    let error = coordinator.activate_fact_extractor(Arc::new(FakeExtractor { spec: model, empty: false, grounded: true }),
        "recipe", &handle).unwrap_err();
    assert!(matches!(&error, genius_locus_kit::GeniusLocusKitError::InvalidManifest { key, .. } if key == "packageId"), "{error:?}");
    coordinator.activate_fact_extractor(Arc::new(FakeExtractor { spec: spec(), empty: false, grounded: true }),
        "recipe", &handle).unwrap();
}

/// The extractor's recipe id roots every fact envelope's `providerRecipeId`
/// and its provider id is part of the `qualityProfileId`; the qualifier's
/// recipe id and its policy's profile id are the qualification envelope's
/// `providerRecipeId` and `qualityProfileId`. Each is refused at activation
/// when it is not ASCII, naming the setting.
/// Swift twin: `DerivationWriteTimeASCIITests.nonASCIIRecipeAndProfileIDsAreRefusedAtActivation`.
#[test]
fn non_ascii_recipe_and_profile_ids_are_refused_at_activation() {
    struct IdQualifier(&'static str);
    impl fact_extraction_kit::FactQualifier for IdQualifier {
        fn package_id(&self)->&str {"classifier-package"}
        fn provider_recipe_id(&self)->&str {self.0}
        fn task_recipe_id(&self)->&str {"filter-v1"}
        fn qualify(&self,_:&fact_extraction_kit::FactQualificationRequest)->Result<fact_extraction_kit::FactQualificationResult,FactExtractionError>{Err(FactExtractionError::Unavailable("never run".into()))}
    }
    let names = |error: &genius_locus_kit::GeniusLocusKitError, setting: &str|
        matches!(error, genius_locus_kit::GeniusLocusKitError::InvalidManifest { key, .. } if key == setting);
    let (mut coordinator, handle, _store) = open();
    let extractor = |model: FactExtractorModelSpec| Arc::new(FakeExtractor { spec: model, empty: false, grounded: true });
    let error = coordinator.activate_fact_extractor(extractor(spec()), "recette-\u{e9}", &handle).unwrap_err();
    assert!(names(&error, "recipeId"), "{error:?}");
    let mut model = spec();
    model.provider_id = "fournisseur-e\u{301}".into();
    let error = coordinator.activate_fact_extractor(extractor(model), "recipe", &handle).unwrap_err();
    assert!(names(&error, "providerId"), "{error:?}");
    let policy = |profile: &str| fact_extraction_kit::FactQualificationPolicy::shadow(profile, vec!["en".into()], 0.8, 0.1);
    let error = coordinator.activate_fact_qualifier(Arc::new(IdQualifier("classifieur-\u{e9}")), policy("profile"),
        Some("en".into()), &handle).unwrap_err();
    assert!(names(&error, "providerRecipeId"), "{error:?}");
    let error = coordinator.activate_fact_qualifier(Arc::new(IdQualifier("classifier-v1")), policy("profil-\u{e9}"),
        Some("en".into()), &handle).unwrap_err();
    assert!(names(&error, "profileId"), "{error:?}");
    // ASCII ids activate.
    coordinator.activate_fact_extractor(extractor(spec()), "recipe", &handle).unwrap();
    coordinator.activate_fact_qualifier(Arc::new(IdQualifier("classifier-v1")), policy("profile"), Some("en".into()), &handle).unwrap();
}

/// The qualifier's template catalog id is every template-selection receipt's
/// catalog and part of the extraction work key, so a non-ASCII value is refused
/// at activation, naming the setting. Swift's `FactQualifier` has no template catalog,
/// so this setting has no Swift twin.
#[test]
fn non_ascii_template_catalog_id_is_refused_at_activation() {
    struct CatalogQualifier(&'static str);
    impl fact_extraction_kit::FactQualifier for CatalogQualifier {
        fn package_id(&self)->&str {"classifier-package"}
        fn provider_recipe_id(&self)->&str {"classifier-v1"}
        fn task_recipe_id(&self)->&str {"filter-v1"}
        fn template_catalog_id(&self)->Option<&str> {Some(self.0)}
        fn qualify(&self,_:&fact_extraction_kit::FactQualificationRequest)->Result<fact_extraction_kit::FactQualificationResult,FactExtractionError>{Err(FactExtractionError::Unavailable("never run".into()))}
    }
    let (mut coordinator, handle, _store) = open();
    let policy = || fact_extraction_kit::FactQualificationPolicy::shadow("profile", vec!["en".into()], 0.8, 0.1);
    let error = coordinator.activate_fact_qualifier(Arc::new(CatalogQualifier("mod\u{e8}les-v1")), policy(),
        Some("en".into()), &handle).unwrap_err();
    assert!(matches!(&error, genius_locus_kit::GeniusLocusKitError::InvalidManifest { key, .. } if key == "templateCatalogId"),
        "{error:?}");
    coordinator.activate_fact_qualifier(Arc::new(CatalogQualifier("templates-v1")), policy(), Some("en".into()), &handle).unwrap();
}
