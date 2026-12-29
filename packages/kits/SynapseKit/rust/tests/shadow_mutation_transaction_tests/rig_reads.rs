//! The rig's read-backs: durable rows, the registry, generations, the token and the models' memory.

use super::*;

impl Rig {
    /// Every row of `table`, read past the tap, in a stable order.
    pub(super) fn rows(&self, table: &str) -> Vec<Row> {
        let mut rows: Vec<Row> = self
            .inner
            .row_store()
            .query(table, None, &[], None, None)
            .expect("read rows")
            .into_iter()
            .map(|row| row.values)
            .collect();
        rows.sort_by_key(|row| format!("{row:?}"));
        rows
    }

    /// The durable state of every SynapseKit table and the caller's table.
    pub(super) fn durable(&self) -> Vec<Vec<Row>> {
        OWNED_TABLES.iter().chain([CALLER_TABLE].iter()).map(|table| self.rows(table)).collect()
    }

    pub(super) fn registry(&self, model: &str) -> Option<Reg> {
        self.rows("vector_generations").into_iter().find_map(|row| {
            if row.get("model_id") != Some(&TypedValue::Text(model.to_string())) {
                return None;
            }
            let serving = match row.get("serving_generation") {
                Some(TypedValue::Int(value)) => *value,
                _ => 0,
            };
            let shadow = match row.get("shadow_generation") {
                Some(TypedValue::Int(value)) => Some(*value),
                _ => None,
            };
            let state = match row.get("shadow_state") {
                Some(TypedValue::Text(value)) => Some(value.clone()),
                _ => None,
            };
            Some(Reg { serving, shadow, state })
        })
    }

    /// Item ids of `model`'s `vectors` rows at `generation`, sorted.
    pub(super) fn items_at(&self, model: &str, generation: i64) -> Vec<String> {
        let mut items: Vec<String> = self
            .rows("vectors")
            .into_iter()
            .filter(|row| {
                row.get("model_id") == Some(&TypedValue::Text(model.to_string()))
                    && row.get("generation") == Some(&TypedValue::Int(generation))
            })
            .filter_map(|row| match row.get("item_id") {
                Some(TypedValue::Text(item)) => Some(item.clone()),
                _ => None,
            })
            .collect();
        items.sort();
        items
    }

    /// The generation of `item`'s row for `model`, when exactly one exists.
    pub(super) fn generation_of(&self, model: &str, item: &str) -> Option<i64> {
        let generations: Vec<i64> = self
            .rows("vectors")
            .into_iter()
            .filter(|row| {
                row.get("model_id") == Some(&TypedValue::Text(model.to_string()))
                    && row.get("item_id") == Some(&TypedValue::Text(item.to_string()))
            })
            .filter_map(|row| match row.get("generation") {
                Some(TypedValue::Int(generation)) => Some(*generation),
                _ => None,
            })
            .collect();
        match generations.as_slice() {
            [one] => Some(*one),
            _ => None,
        }
    }

    /// Generations of `model`'s persisted `hnsw_graph` rows, sorted and deduplicated.
    pub(super) fn graph_generations(&self, model: &str) -> Vec<i64> {
        let generations: BTreeSet<i64> = self
            .rows("hnsw_graph")
            .into_iter()
            .filter(|row| row.get("model_id") == Some(&TypedValue::Text(model.to_string())))
            .filter_map(|row| match row.get("generation") {
                Some(TypedValue::Int(generation)) => Some(*generation),
                _ => None,
            })
            .collect();
        generations.into_iter().collect()
    }

    pub(super) fn token(&self) -> Option<i64> {
        self.rows(CALLER_TABLE).into_iter().find_map(|row| match row.get("value") {
            Some(TypedValue::Int(value)) => Some(*value),
            _ => None,
        })
    }

    pub(super) fn memory(&self) -> Memory {
        let models = [MODEL, OTHER_MODEL, THIRD_MODEL];
        Memory {
            serving: models.iter().map(|m| self.store.serving_generation(m).expect("serving generation")).collect(),
            peaks: models.iter().map(|m| self.store.peak_shadow_storage_bytes(m)).collect(),
            building: self
                .store
                .building_shadow_generations()
                .expect("building shadows")
                .into_iter()
                .collect(),
        }
    }
}
