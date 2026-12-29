// codechi:test zit
//! One batch writes the shared vector's bytes and equals the reference fold.

use std::collections::BTreeMap;

use corpus_kit_providers::wing_lexicon_store::WingLexiconChange;

use super::support::*;

#[test]
fn one_batch_writes_the_shared_vector_bytes() {
    let vector = vector();
    let now = vector["now"].as_i64().unwrap();
    for wing in vector["wings"].as_array().unwrap() {
        let (storage, store) = prepared(memory());
        let wing_id = wing["wingID"].as_str().unwrap();
        let batch = changes(wing);
        in_transaction(&storage, &mut |tx| store.fold_mutations(wing_id, &batch, now, &tx.row_store()).map_err(fail));
        let (counts, references) = snapshot(&storage);
        let expected = &wing["expected"];
        assert_eq!(counts.len(), 1, "{wing_id}");
        assert_eq!(String::from_utf8(counts[0].0.clone()).unwrap(), expected["counts"].as_str().unwrap(), "{wing_id} blob bytes");
        assert_eq!(counts[0].1, expected["docCount"].as_i64().unwrap(), "{wing_id} doc count");
        assert_eq!(counts[0].2, expected["vocabSize"].as_i64().unwrap(), "{wing_id} vocab size");
        let want: Vec<(String, i64, String)> = expected["references"].as_array().unwrap().iter().map(|r| (
            r["contentID"].as_str().unwrap().to_string(), r["revision"].as_i64().unwrap(), r["digest"].as_str().unwrap().to_string()
        )).collect();
        let got: Vec<(String, i64, String)> = references.into_iter().map(|(id, rev, digest, _)| (id, rev, digest)).collect();
        assert_eq!(got, want, "{wing_id} references");
    }
}

#[test]
fn one_batch_equals_the_reference_fold() {
    let vector = vector();
    let now = vector["now"].as_i64().unwrap();
    let mut wings: Vec<(String, Vec<WingLexiconChange>)> = vector["wings"].as_array().unwrap().iter()
        .map(|w| (w["wingID"].as_str().unwrap().to_string(), changes(w))).collect();
    wings.push((BULK_WING.into(), bulk()));
    for (wing_id, batch) in &wings {
        let (storage, store) = prepared(memory());
        in_transaction(&storage, &mut |tx| store.fold_mutations(wing_id, batch, now, &tx.row_store()).map_err(fail));
        let mut model = ReferenceFold::default();
        for change in batch { model.apply(change); }
        assert!(model.written);
        let (counts, references) = snapshot(&storage);
        assert_eq!(counts.len(), 1, "{wing_id}");
        let blob: serde_json::Value = serde_json::from_slice(&counts[0].0).unwrap();
        assert_eq!(blob["dirty"], true);
        assert_eq!(blob["reason"].as_str(), model.reason.as_deref(), "{wing_id} reason");
        assert_eq!(blob["membershipRevision"].as_str(), Some(model.membership_revision.as_str()), "{wing_id} revision");
        assert!(blob.get("generation").is_none());
        let pairs: BTreeMap<String, BTreeMap<String, u64>> = serde_json::from_value(blob["pairs"].clone()).unwrap();
        assert!(pairs == model.pairs, "{wing_id} pairs: {} terms against {}", pairs.len(), model.pairs.len());
        assert_eq!(counts[0].1, model.count as i64, "{wing_id} doc count");
        assert_eq!(counts[0].2, model.pairs.len() as i64);
        let got: Vec<(String, i64, String)> = references.into_iter().map(|(id, rev, digest, _)| (id, rev, digest)).collect();
        let want: Vec<(String, i64, String)> = model.refs.iter().map(|(id, (rev, digest))| (id.clone(), *rev, digest.clone())).collect();
        assert_eq!(got, want, "{wing_id} references");
    }
}
