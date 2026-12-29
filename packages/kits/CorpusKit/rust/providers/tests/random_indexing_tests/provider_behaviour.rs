// codechi:test rit
//! Representation profiles, an empty or single-document corpus, and relatedness after training.

use corpus_kit_providers::{RandomIndexingProvider, RI_WINDOW};
use synapsekit::EmbeddingProvider;

/// SPEC RI representations; twin RandomIndexingTests.representationIdentityDimensionsAndPersistence.
#[test]
fn representation_identity_dimensions_and_persistence() {
    use corpus_kit::TrainableEmbeddingBasis;
    use synapsekit::RIRepresentation;

    let profiles = [RIRepresentation::Int8_512, RIRepresentation::Int8_2048, RIRepresentation::Fp32_2048];
    let mut vectors = Vec::new();
    let mut counts = Vec::new();
    for profile in profiles {
        let mut provider = RandomIndexingProvider::with_representation(profile);
        provider.train_on_corpus(&["birthday march jordan", "orchard apples planting", "compiler memory crash"]);
        provider.finalize_training();
        let vector = provider.embed_float("birthday jordan").unwrap();
        assert_eq!(provider.model_id(), profile.model_id());
        assert_eq!(provider.model_version(), profile.model_version());
        assert_eq!(vector.len(), profile.dimensions());
        let restored = RandomIndexingProvider::from_serialized_basis(&provider.serialize_basis()).unwrap();
        assert_eq!(restored.model_id(), profile.model_id());
        assert_eq!(restored.embed_float("birthday jordan").unwrap(), vector);
        vectors.push(vector);
        counts.push(provider.serialize_counts());
    }
    assert_ne!(vectors[0].as_slice(), &vectors[1][..512]);
    for (i, profile) in profiles.into_iter().enumerate() {
        for (j, bytes) in counts.iter().enumerate() {
            if i != j {
                assert!(RandomIndexingProvider::with_representation(profile).restore_counts(bytes).is_err());
            }
        }
    }
}

// MARK: - Additional behavioural tests

/// SPEC:1645-1649; twin: RandomIndexingTests.singleDocumentCorpusHasNoSignal.
#[test]
fn single_document_corpus_has_no_signal() {
    let mut provider = RandomIndexingProvider::new();
    provider.train(&["car", "engine", "drive"], RI_WINDOW);
    provider.finalize();
    assert!(provider.context_vector_for_term("car").is_some());
    assert!(provider.embed_float("car engine").unwrap().is_empty());
    assert_eq!(provider.embed("car engine").unwrap(), engram_lib::Engram::ZERO);
}

#[test]
fn embed_empty_returns_zero_engram_conformance() {
    let provider = RandomIndexingProvider::new();
    use engram_lib::Engram;
    assert_eq!(provider.embed("").unwrap(), Engram::ZERO);
}

#[test]
fn semantic_relatedness_holds_after_training() {
    let corpus = vec![
        vec!["car", "engine", "drive", "road", "vehicle"],
        vec!["vehicle", "road", "transport", "car", "fuel"],
        vec!["engine", "fuel", "combustion", "power", "car"],
        vec!["dog", "bark", "run", "fetch", "animal"],
        vec!["animal", "run", "cat", "dog", "pet"],
    ];

    let mut provider = RandomIndexingProvider::new();
    for doc in &corpus {
        provider.train(doc, RI_WINDOW);
    }
    provider.finalize();

    let car = provider.embed_float("car").unwrap();
    let vehicle = provider.embed_float("vehicle").unwrap();
    let dog = provider.embed_float("dog").unwrap();

    assert!(!car.is_empty() && !vehicle.is_empty() && !dog.is_empty());

    let car_vehicle_sim: f32 = car.iter().zip(vehicle.iter()).map(|(&a, &b)| a * b).sum();
    let car_dog_sim: f32 = car.iter().zip(dog.iter()).map(|(&a, &b)| a * b).sum();

    // car and vehicle share context (both appear with "road", "engine", etc.);
    // car and dog share no meaningful context in this corpus.
    assert!(
        car_vehicle_sim > car_dog_sim,
        "car↔vehicle ({car_vehicle_sim}) must be closer than car↔dog ({car_dog_sim})"
    );
}
