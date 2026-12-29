// matrix/record_store/matrix_record_store.rs — the record store and its schema.
// Each impl block lives in the `matrix_record_store/` folder beside this file.

use persistence_kit::*;
use std::sync::Arc;

use crate::matrix::record_store::MatrixRecordError;

mod attach;
mod calibration;
mod load;
mod prune;
mod publish;
mod stage;
mod state;

#[derive(Clone)]
pub struct MatrixRecordStore {
    pub(crate) storage: Arc<dyn Storage>,
}
impl MatrixRecordStore {
    pub fn new(storage: Arc<dyn Storage>) -> Self {
        Self { storage }
    }
    pub fn schema_declaration() -> SchemaDeclaration {
        use ColumnDeclaration as C;
        fn table(name: &str, cols: Vec<ColumnDeclaration>, key: &[&str]) -> TableDeclaration {
            TableDeclaration::new(name, cols, key.iter().map(|s| s.to_string()).collect())
        }
        SchemaDeclaration::new(
            "GeniusLocusKitMatrixRecords",
            2,
            vec![
                table(
                    "matrix_state",
                    vec![
                        C::text("estate_id"),
                        C::text("active_generation").nullable(),
                        C::text("migration_phase"),
                        C::int("reclaimed_bytes"),
                        C::text("reason").nullable(),
                        C::json("ext").nullable(),
                    ],
                    &["estate_id"],
                ),
                table(
                    "matrix_generations",
                    vec![
                        C::text("estate_id"),
                        C::text("generation"),
                        C::text("phase"),
                        C::int("cell_count"),
                        C::int("live_row_count"),
                        C::int("last_physical_ms"),
                        C::int("last_logical"),
                        C::int("last_node"),
                        C::int("temporal_physical_ms"),
                        C::int("temporal_logical"),
                        C::int("temporal_node"),
                        C::int("decayed_as_of_ms"),
                        C::timestamp("updated_at"),
                        C::json("ext").nullable(),
                    ],
                    &["estate_id", "generation"],
                ),
                table(
                    "matrix_cells",
                    vec![
                        C::text("estate_id"),
                        C::text("generation"),
                        C::text("cell_id"),
                        C::text("family"),
                        C::text("a_field"),
                        C::text("a_kind"),
                        C::text("a_value"),
                        C::text("b_field"),
                        C::text("b_kind"),
                        C::text("b_value"),
                        C::int("lag"),
                        C::int("count").nullable(),
                        C::float("decayed").nullable(),
                        C::json("ext").nullable(),
                    ],
                    &["estate_id", "generation", "cell_id"],
                ),
                table(
                    "matrix_calibration",
                    vec![
                        C::text("estate_id"),
                        C::text("model_id"),
                        C::int("bucket"),
                        C::int("count"),
                        C::float("success_rate"),
                        C::float("updated_seconds").nullable(),
                        C::json("ext").nullable(),
                    ],
                    &["estate_id", "model_id", "bucket"],
                ),
            ],
        )
    }
    /// Create the matrix tables when the storage does not hold them. For the
    /// estate upgrade; an open estate uses `attach`.
    pub fn prepare(&self) -> Result<(), MatrixRecordError> {
        Ok(self.storage.open(&Self::schema_declaration())?)
    }
}
