// codechi:test rit
// The `"encoder"` provider value, its failure contract with no or a wrong
// model directory, and the two companion manifest keys with their defaults.

use genius_locus_kit::EstateCoordinator;

use super::support::{open_one, FixedDirectoryResolver};

#[test]
fn wire_strings_and_defaults() {
    assert_eq!(EstateCoordinator::ENCODER_PROVIDER_ID, "encoder");
    assert_eq!(EstateCoordinator::ENCODER_HEAD_META_KEY, "encoder_head");
    assert_eq!(EstateCoordinator::ENCODER_BATCH_META_KEY, "encoder_batch");
    assert_ne!(
        EstateCoordinator::ENCODER_HEAD_META_KEY,
        EstateCoordinator::EMBEDDING_PROVIDER_META_KEY
    );
    assert_eq!(EstateCoordinator::DEFAULT_ENCODER_HEAD, 30);
    assert_eq!(EstateCoordinator::DEFAULT_ENCODER_BATCH, 64);
}

#[test]
fn encoder_without_model_directory_registers_nothing_and_does_not_panic() {
    let (mut coord, handle) = open_one();
    coord
        .provision_embedding_provider(&handle, EstateCoordinator::ENCODER_PROVIDER_ID)
        .expect("provision");
    // Default resolver → no directory → one stderr line, no encoder.
    coord.apply_provisioned_embedding_provider(&handle);
    assert!(coord.registered_span_encoder(&handle).is_none());
}

#[test]
fn encoder_with_wrong_vocab_directory_registers_nothing_and_does_not_panic() {
    // The model directory goes when the test ends, pass or panic.
    let dir = crate::scratch::ScratchDir::new("encoder-act");
    std::fs::write(dir.join("vocab.txt"), b"[PAD]\n[UNK]\n[CLS]\n[SEP]\nhello\n").unwrap();

    let (mut coord, handle) = open_one();
    coord.set_model_directory_resolver(Box::new(FixedDirectoryResolver(dir.to_path_buf())));
    coord
        .provision_embedding_provider(&handle, EstateCoordinator::ENCODER_PROVIDER_ID)
        .expect("provision");
    // Resolver answers; the factory reports TokenizerMismatch; the
    // coordinator swallows it (one stderr line).
    coord.apply_provisioned_embedding_provider(&handle);
    assert!(coord.registered_span_encoder(&handle).is_none());
}

#[test]
fn encoder_head_and_batch_round_trip_with_defaults_on_malformed_values() {
    let (coord, handle) = open_one();
    assert_eq!(coord.provisioned_encoder_head(&handle), EstateCoordinator::DEFAULT_ENCODER_HEAD);
    assert_eq!(coord.provisioned_encoder_batch(&handle), EstateCoordinator::DEFAULT_ENCODER_BATCH);

    coord.provision_encoder_head(&handle, 45).expect("head");
    coord.provision_encoder_batch(&handle, 8).expect("batch");
    assert_eq!(coord.provisioned_encoder_head(&handle), 45);
    assert_eq!(coord.provisioned_encoder_batch(&handle), 8);

    // Malformed / non-positive values never break a read: default.
    let estate = coord.estate_for(&handle).expect("estate");
    estate.set_meta(EstateCoordinator::ENCODER_HEAD_META_KEY, "thirty").unwrap();
    estate.set_meta(EstateCoordinator::ENCODER_BATCH_META_KEY, "0").unwrap();
    assert_eq!(coord.provisioned_encoder_head(&handle), EstateCoordinator::DEFAULT_ENCODER_HEAD);
    assert_eq!(coord.provisioned_encoder_batch(&handle), EstateCoordinator::DEFAULT_ENCODER_BATCH);
}

#[test]
fn close_drops_the_span_encoder_registration_slot() {
    // No encoder can load here, so this pins the close path indirectly: a
    // closed handle answers None and does not panic.
    let (mut coord, handle) = open_one();
    coord.close(&handle).expect("close");
    assert!(coord.registered_span_encoder(&handle).is_none());
}

/// `provision_default_encoder_if_absent` writes `"encoder"` only when the
/// estate names no provider, and never overwrites a named one. Swift twin:
/// EncoderActivationTests.provisionDefaultEncoder.
#[test]
fn default_encoder_provisioning_writes_once_and_never_overwrites() {
    let (coord, handle) = open_one();
    assert_eq!(coord.provisioned_embedding_provider(&handle).unwrap(), None);
    assert!(coord.provision_default_encoder_if_absent(&handle).unwrap());
    assert_eq!(
        coord.provisioned_embedding_provider(&handle).unwrap().as_deref(),
        Some(EstateCoordinator::ENCODER_PROVIDER_ID)
    );
    // Idempotent: a second call writes nothing.
    assert!(!coord.provision_default_encoder_if_absent(&handle).unwrap());
    // A named provider is never overwritten.
    coord.provision_embedding_provider(&handle, "apple-nl-v1").unwrap();
    assert!(!coord.provision_default_encoder_if_absent(&handle).unwrap());
    assert_eq!(
        coord.provisioned_embedding_provider(&handle).unwrap().as_deref(),
        Some("apple-nl-v1")
    );
    // A cleared key is absent again and the default returns.
    coord.provision_embedding_provider(&handle, "").unwrap();
    assert!(coord.provision_default_encoder_if_absent(&handle).unwrap());
    assert_eq!(
        coord.provisioned_embedding_provider(&handle).unwrap().as_deref(),
        Some(EstateCoordinator::ENCODER_PROVIDER_ID)
    );
}
