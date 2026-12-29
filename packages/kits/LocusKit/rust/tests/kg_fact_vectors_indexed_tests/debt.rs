// codechi:test zit
//! Pins 4 to 7: the debt batch and count, retired holders (withdrawal admits a
//! prior bitmap carrying the bit), and activation putting active facts back in debt.

use locus_kit::encoder_model_store::{EncoderModelRow, EncoderModelStore, Pooling};
use locus_kit::kg_fact::KGFact;

use super::support::{NOW, each_store, fact};

#[test]
fn debt_batch_and_count() {
    each_store("debt", |store| {
        for id in ["f3", "f1", "f2", "f4"] {
            store.add_kg_fact(&fact(id, 0)).unwrap();
        }
        store.set_fact_vectors_indexed("f2", true).unwrap();
        store.withdraw_kg_fact("f4", "test", None, NOW).unwrap();

        assert_eq!(store.count_fact_vector_debt().unwrap(), 2);
        let ids = |v: Vec<KGFact>| v.into_iter().map(|f| f.id).collect::<Vec<_>>();
        assert_eq!(ids(store.fact_vector_debt_batch(10, None).unwrap()), vec!["f1", "f3"]);
        assert_eq!(ids(store.fact_vector_debt_batch(1, None).unwrap()), vec!["f1"]);
        assert_eq!(ids(store.fact_vector_debt_batch(10, Some("f1")).unwrap()), vec!["f3"]);
        assert_eq!(
            store.retired_fact_vector_holders(10, None).unwrap(),
            vec!["f4".to_string()],
            "a withdrawal sets the bit, so the retired fact is swept once"
        );
        assert_eq!(store.count_retired_fact_vector_holders().unwrap(), 1);
    });
}

#[test]
fn retired_holders() {
    each_store("holders", |store| {
        store.add_kg_fact(&fact("h1", 0)).unwrap();
        store.add_kg_fact(&fact("h2", 0)).unwrap();
        store.set_fact_vectors_indexed("h1", true).unwrap();
        store.set_fact_vectors_indexed("h2", true).unwrap();
        // Withdrawing a fact whose prior operational bitmap carries bit 14
        // goes through the audit gate; bit 14 lies in the feature_flags
        // bitset slot.
        store.withdraw_kg_fact("h1", "test", None, NOW).unwrap();

        assert_eq!(store.retired_fact_vector_holders(10, None).unwrap(), vec!["h1".to_string()]);
        assert_eq!(store.count_retired_fact_vector_holders().unwrap(), 1);
        assert_eq!(store.count_fact_vector_debt().unwrap(), 0, "a retired fact is never owed");
        store.set_fact_vectors_indexed("h1", false).unwrap();
        assert!(store.retired_fact_vector_holders(10, None).unwrap().is_empty());

        // Paging: the read resumes after `after_fact_id`, in id order.
        store.set_fact_vectors_indexed("h1", true).unwrap();
        store.withdraw_kg_fact("h2", "test", None, NOW).unwrap();
        assert_eq!(store.retired_fact_vector_holders(10, None).unwrap(), vec!["h1".to_string(), "h2".to_string()]);
        assert_eq!(store.retired_fact_vector_holders(1, None).unwrap(), vec!["h1".to_string()]);
        assert_eq!(store.retired_fact_vector_holders(10, Some("h1")).unwrap(), vec!["h2".to_string()]);
        assert!(store.retired_fact_vector_holders(10, Some("h2")).unwrap().is_empty());
    });
}

#[test]
fn activation_puts_active_facts_back_in_debt() {
    each_store("activate", |store| {
        let registry = EncoderModelStore::new(store.storage().expect("storage"));
        registry
            .upsert(&EncoderModelRow {
                model_id: "model-a".to_string(),
                model_version: "r1".to_string(),
                dim: 4,
                query_prefix: String::new(),
                doc_prefix: String::new(),
                pooling: Pooling::Mean,
                tokenizer_hash: "h".to_string(),
                window_words: 60,
                overlap_divisor: 2,
                max_spans: 4,
                max_sequence: 256,
                state_bitmap: 0,
            })
            .unwrap();
        for id in ["a1", "a2", "r1"] {
            store.add_kg_fact(&fact(id, 1 << 13)).unwrap();
            store.set_fact_vectors_indexed(id, true).unwrap();
        }
        store.withdraw_kg_fact("r1", "test", None, NOW).unwrap();
        assert_eq!(store.count_fact_vector_debt().unwrap(), 0);

        registry.activate("model-a").unwrap();

        assert_eq!(
            store.count_fact_vector_debt().unwrap(),
            2,
            "every active fact owes vectors under the new model"
        );
        let debt: Vec<String> =
            store.fact_vector_debt_batch(10, None).unwrap().into_iter().map(|f| f.id).collect();
        assert_eq!(debt, vec!["a1", "a2"]);
        let a1 = store.get_kg_fact("a1").unwrap().expect("a1");
        assert_eq!(a1.operational_bitmap, 1 << 13, "only bit 14 is cleared");
        assert_eq!(
            store.retired_fact_vector_holders(10, None).unwrap(),
            vec!["r1".to_string()],
            "a retired holder's rows still need deleting, so its bit stays"
        );
    });
}
