// codechi:test rit
//! Contract vectors; expected coefficients and ranks are fixture-authored.
use std::{collections::BTreeSet, sync::Arc};
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use serde::Deserialize;
use synapsekit::{RIRepresentation, VectorKind, VectorPayload, VectorStore};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Profile { name: String, dimensions: usize, kind: String, payload_bytes: usize, maximum_absolute_error: f32 }
#[derive(Deserialize)]
struct Source { id: String, prefix: Vec<f32> }
#[derive(Deserialize)]
struct Known { prefix: Vec<f32>, coefficients: Vec<i8>, scale: f32 }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Replacement { source_id: String, old_prefix: Vec<f32>, new_prefix: Vec<f32> }
/// Exact stored bytes for `storage_payload` over `known_quantization.prefix`
/// zero-extended to `dimensions`; every byte past `prefix_hex` is zero.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoragePayloadCase { model_id: String, dimensions: usize, kind: String, prefix_hex: String, byte_count: usize, scale_bits: Option<u32> }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Fixture { profiles: Vec<Profile>, query_prefix: Vec<f32>, sources: Vec<Source>, expected_rank: Vec<String>, known_quantization: Known, replacement: Replacement, storage_payload: Vec<StoragePayloadCase> }
fn fixture() -> Fixture { serde_json::from_str(include_str!("../../../GeniusLocusKit/Tests/Fixtures/adr032033/P02-representations.json")).unwrap() }
const PROFILES: [RIRepresentation; 3] = [RIRepresentation::Fp32_2048, RIRepresentation::Int8_2048, RIRepresentation::Int8_512];
const NOW: i64 = 1_700_000_000;
fn expanded(prefix: &[f32], dimensions: usize) -> Vec<f32> { let mut v = prefix.to_vec(); v.resize(dimensions, 0.); v }
fn backing() -> Arc<dyn Storage> { Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())) }

#[test]
fn known_vector_round_trip() {
    let f = fixture();
    assert_eq!(PROFILES.iter().map(|p| p.raw_value()).collect::<BTreeSet<_>>(), f.profiles.iter().map(|p| p.name.as_str()).collect());
    assert_eq!(RIRepresentation::Fp32_2048.model_id(), "random-indexing-v1");
    assert_eq!(PROFILES.iter().map(|p| p.model_id()).collect::<BTreeSet<_>>().len(), 3);
    for profile in f.profiles {
        let representation = *PROFILES.iter().find(|p| p.raw_value() == profile.name).unwrap();
        assert_eq!(representation.dimensions(), profile.dimensions);
        let vector = expanded(&f.known_quantization.prefix, profile.dimensions);
        let payload = representation.encode(&vector).expect("encode profile");
        assert_eq!(payload.bytes.len(), profile.payload_bytes);
        assert_eq!(payload.dim as usize, profile.dimensions);
        assert_eq!(payload.kind, representation.kind());
        if profile.kind == "int8" {
            assert_eq!(payload.bytes[..4].iter().map(|b| *b as i8).collect::<Vec<_>>(), f.known_quantization.coefficients);
            assert!((payload.scale.unwrap() - f.known_quantization.scale).abs() <= 0.0000001);
        } else { assert_eq!(payload.scale, None); }
        let decoded = representation.decode(&payload).expect("decode profile");
        assert_eq!(decoded.len(), vector.len());
        assert!(decoded.iter().zip(vector).all(|(a,b)| (a-b).abs() <= profile.maximum_absolute_error));
    }
}

fn hex_bytes(hex: &str) -> Vec<u8> {
    (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect()
}

#[test]
fn storage_payload_matches_shared_bytes() {
    let f = fixture();
    assert_eq!(f.storage_payload.iter().filter_map(|c| RIRepresentation::for_model_id(&c.model_id)).map(|p| p.raw_value()).collect::<BTreeSet<_>>(),
        PROFILES.iter().map(|p| p.raw_value()).collect::<BTreeSet<_>>());
    for expected in &f.storage_payload {
        let payload = RIRepresentation::storage_payload(&expanded(&f.known_quantization.prefix, expected.dimensions), &expected.model_id)
            .expect("storage payload");
        let kind = if expected.kind == "int8" { VectorKind::Int8 } else { VectorKind::Float32 };
        assert_eq!(payload.kind, kind, "{}", expected.model_id);
        assert_eq!(payload.dim as usize, expected.dimensions);
        assert_eq!(payload.scale.map(f32::to_bits), expected.scale_bits, "{}", expected.model_id);
        let prefix = hex_bytes(&expected.prefix_hex);
        assert_eq!(payload.bytes.len(), expected.byte_count, "{}", expected.model_id);
        assert_eq!(&payload.bytes[..prefix.len()], prefix.as_slice(), "{}", expected.model_id);
        assert!(payload.bytes[prefix.len()..].iter().all(|b| *b == 0));
    }
}

#[test]
fn rejects_incompatible_payloads() {
    let f = fixture();
    for representation in PROFILES {
        let n = representation.dimensions();
        let valid = if representation.kind() == VectorKind::Float32 {
            VectorPayload::from_f32(&expanded(&f.known_quantization.prefix,n))
        } else {
            let mut bytes = f.known_quantization.coefficients.iter().map(|n| *n as u8).collect::<Vec<_>>(); bytes.resize(n,0);
            VectorPayload { kind: VectorKind::Int8, dim: n as u32, bytes, scale: Some(f.known_quantization.scale) }
        };
        representation.validate(&valid).expect("valid fixture payload");
        let malformed = [
            VectorPayload { dim: (n+1) as u32, ..valid.clone() },
            VectorPayload { bytes: valid.bytes[..valid.bytes.len()-1].to_vec(), ..valid.clone() },
            VectorPayload { kind: if valid.kind == VectorKind::Int8 { VectorKind::Float32 } else { VectorKind::Int8 }, ..valid.clone() },
        ];
        for payload in malformed { assert!(representation.validate(&payload).is_err()); }
        if valid.kind == VectorKind::Int8 {
            for scale in [None,Some(0.),Some(-1.),Some(f32::INFINITY),Some(f32::NAN)] {
                assert!(representation.validate(&VectorPayload { scale, ..valid.clone() }).is_err());
            }
        } else { assert!(representation.validate(&VectorPayload::from_f32(&expanded(&[f32::INFINITY],n))).is_err()); }
        assert!(representation.encode(&vec![0.;n-1]).is_err());
        assert!(representation.encode(&expanded(&[f32::NAN],n)).is_err());
    }
}

#[test]
fn stored_representation_ranking_and_isolation() {
    let f = fixture(); let vectors = VectorStore::open(backing()).unwrap();
    for representation in PROFILES {
        for source in &f.sources {
            vectors.add_ri_representation(&source.id,1,&expanded(&source.prefix,representation.dimensions()),representation,NOW).unwrap();
        }
    }
    for representation in PROFILES {
        let query = expanded(&f.query_prefix,representation.dimensions());
        let rows = vectors.find_nearest_ri_representation(&query,representation,f.sources.len(), |_|true).unwrap();
        assert_eq!(rows.iter().map(|r| r.item_id.as_str()).collect::<Vec<_>>(), f.expected_rank.iter().map(String::as_str).collect::<Vec<_>>());
        assert!(rows.iter().all(|r| r.model_id == representation.model_id()));
        let admitted = vectors.find_nearest_ri_representation(&query,representation,1, |id|id!="axis").unwrap();
        assert_eq!(admitted.iter().map(|r| r.item_id.as_str()).collect::<Vec<_>>(),vec!["near"]);
        assert!(vectors.find_nearest_ri_representation(&query[..query.len()-1],representation,1, |_|true).is_err());
    }
}

#[test]
fn replacement_resume_preserves_serving_rows() {
    let f = fixture(); let backing = backing(); let vectors = VectorStore::open(backing.clone()).unwrap();
    let target = RIRepresentation::Int8_2048; let baseline = RIRepresentation::Fp32_2048;
    let old = expanded(&f.replacement.old_prefix,target.dimensions());
    let new = expanded(&f.replacement.new_prefix,target.dimensions());
    for profile in [baseline,target] { vectors.add_ri_representation(&f.replacement.source_id,1,&old,profile,NOW).unwrap(); }
    vectors.begin_shadow_generation(&[target.model_id()]).unwrap();
    vectors.add_ri_representation(&f.replacement.source_id,1,&new,target,NOW).unwrap();
    let reopened = VectorStore::open(backing).unwrap();
    let prior = reopened.find_nearest_ri_representation(&old,target,10, |_|true).unwrap();
    assert_eq!(prior.len(),1); assert_eq!(prior[0].distance,0); assert_eq!(prior[0].generation,0);
    let generations = reopened.begin_shadow_generation(&[target.model_id()]).unwrap();
    let generation = generations[target.model_id()];
    for _ in 0..2 { reopened.add_ri_representation(&f.replacement.source_id,1,&new,target,NOW).unwrap(); }
    reopened.publish_shadow_generation(&[target.model_id()]).unwrap();
    let next = reopened.find_nearest_ri_representation(&new,target,10, |_|true).unwrap();
    assert_eq!(next.len(),1); assert_eq!(next[0].item_id,f.replacement.source_id); assert_eq!(next[0].distance,0); assert_eq!(next[0].generation,generation);
    let unchanged = reopened.find_nearest_ri_representation(&old,baseline,10, |_|true).unwrap();
    assert_eq!(unchanged.len(),1); assert_eq!(unchanged[0].item_id,f.replacement.source_id); assert_eq!(unchanged[0].distance,0); assert_eq!(unchanged[0].generation,0);
}
