use super::t_encoder_models::T_ENCODER_MODELS;
use super::{EncoderModelRow, EncoderModelStore};
use crate::declared_state_raws;
use crate::drawer_operational::DrawerFeatureFlags;
use crate::error::LocusKitError;
use crate::kg_fact::KGFact;
use crate::registry_active_bit::RegistryActiveBit;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};
use persistence_kit::{with_transaction, IsolationLevel};
use std::collections::BTreeMap;

const T_DRAWERS: &str = "drawers";
const T_KG_FACTS: &str = "kg_facts";

impl EncoderModelStore {
    /// Make `model_id` the one active row and clear bit 27 (`SPAN_INDEXED`)
    /// on every drawer that carries it, and kg-fact bit 14
    /// (`FACT_VECTORS_INDEXED_FLAG`) on every ACTIVE fact that carries it,
    /// all in one transaction, so the span-encode duty re-encodes the
    /// estate's drawers and facts under the new model. Idempotent:
    /// activating the already-active model still clears the bits (a forced
    /// re-encode), which is the safe direction.
    ///
    /// A RETIRED fact keeps bit 14: on a retired fact the bit means "span
    /// vectors may still exist and must be deleted", and the duty's
    /// retired-fact sweep deletes them under every registered model lane, the
    /// one being replaced included. Clearing it here would orphan those rows.
    ///
    /// An ACTIVE fact's rows under the replaced model stay in place when its
    /// bit is cleared; activation does not reclaim rows by model (SynapseKit's
    /// `reclaim_retired_vector_rows` runs only from `mootx01 upgrade`, over
    /// the retired dense-family ids). Those rows cannot be orphaned by a later
    /// retirement: every kg-fact retire in the drawer store
    /// (`withdraw_kg_fact` and the extraction publication's replacement
    /// retire) sets bit 14 on the retired row, so the sweep deletes the
    /// fact's rows under every lane whatever the bit read before the retire.
    ///
    /// Returns the number of drawers whose bit 27 was cleared (the fact
    /// clear is not counted); `InvalidContent` when no row has `model_id`.
    pub fn activate(&self, model_id: &str) -> Result<usize, LocusKitError> {
        // One block, every write through the block's own handle (PERSISTENCEKIT_SPEC B-2a).
        let mut outcome = None;
        with_transaction(
            self.storage.as_ref(),
            IsolationLevel::Serializable,
            |txn| {
                let row_store = txn.row_store();
                outcome = Some((|| -> Result<usize, LocusKitError> {
                    RegistryActiveBit::activate(
                        row_store.as_ref(),
                        T_ENCODER_MODELS,
                        "model_id",
                        model_id,
                        EncoderModelRow::ACTIVE_FLAG,
                    )?;
                    // Estate-wide bit 27 clear: projected read of the rows that carry
                    // the bit, then one UPDATE per row with the literal cleared value
                    // (RowStore has no bitwise UPDATE expression).
                    let carriers = row_store
                        .query_projected(
                            T_DRAWERS,
                            &["id", "operationalBitmap"],
                            Some(&StoragePredicate::BitmaskAll {
                                column: Column::new(T_DRAWERS, "operationalBitmap"),
                                mask: DrawerFeatureFlags::SPAN_INDEXED,
                            }),
                            &[],
                            None,
                            None,
                        )
                        .map_err(LocusKitError::Storage)?;
                    let mut cleared = 0usize;
                    for row in &carriers {
                        let id = match row.get("id") {
                            Some(TypedValue::Text(s)) => s.clone(),
                            _ => continue,
                        };
                        let current = match row.get("operationalBitmap") {
                            Some(TypedValue::Bitmap(b)) => *b,
                            Some(TypedValue::Int(i)) => *i,
                            _ => 0,
                        };
                        let mut values = BTreeMap::new();
                        values.insert(
                            "operationalBitmap".to_string(),
                            TypedValue::Bitmap(current & !DrawerFeatureFlags::SPAN_INDEXED),
                        );
                        cleared += row_store
                            .update(
                                T_DRAWERS,
                                values,
                                &StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(id)), // id-binding: stored-row key
                            )
                            .map_err(LocusKitError::Storage)?;
                    }
                    // Estate-wide fact bit 14 clear, active facts only, the same
                    // projected-read-then-literal-update shape as the drawer clear.
                    let fact_carriers = row_store
                        .query_projected(
                            T_KG_FACTS,
                            &["id", "operationalBitmap"],
                            Some(&StoragePredicate::And(vec![
                                declared_state_raws::membership(
                                    Column::new(T_KG_FACTS, "g_state_cluster"),
                                    declared_state_raws::CURRENTLY_BELIEVED,
                                ),
                                StoragePredicate::BitmaskAll {
                                    column: Column::new(T_KG_FACTS, "operationalBitmap"),
                                    mask: KGFact::FACT_VECTORS_INDEXED_FLAG,
                                },
                            ])),
                            &[],
                            None,
                            None,
                        )
                        .map_err(LocusKitError::Storage)?;
                    for row in &fact_carriers {
                        let id = match row.get("id") {
                            Some(TypedValue::Text(s)) => s.clone(),
                            _ => continue,
                        };
                        let current = match row.get("operationalBitmap") {
                            Some(TypedValue::Bitmap(b)) => *b,
                            Some(TypedValue::Int(i)) => *i,
                            _ => 0,
                        };
                        let mut values = BTreeMap::new();
                        values.insert(
                            "operationalBitmap".to_string(),
                            TypedValue::Bitmap(current & !KGFact::FACT_VECTORS_INDEXED_FLAG),
                        );
                        row_store
                            .update(
                                T_KG_FACTS,
                                values,
                                &StoragePredicate::Eq(Column::new(T_KG_FACTS, "id"), TypedValue::Text(id)),
                            )
                            .map_err(LocusKitError::Storage)?;
                    }
                    Ok(cleared)
                })()?);
                Ok(())
            },
            LocusKitError::Storage,
        )?;
        Ok(outcome.expect("the block ran"))
    }
}
