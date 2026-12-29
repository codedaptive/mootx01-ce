// matrix/record_store/matrix_record_store/load.rs — reads the active (or a named)
// generation back into a matrix tier.
use persistence_kit::*;

use super::MatrixRecordStore;
use crate::matrix::record_store::cell_rows::coord;
use crate::matrix::record_store::helpers::{corrupt, generation, integer, text, watermark};
use crate::matrix::record_store::{string, MatrixRecordError, BATCH_SIZE};
use crate::matrix::{MatrixCoOccurKey, MatrixFieldCell, MatrixTemporalKey, MatrixTier};

impl MatrixRecordStore {
    pub fn load(&self, id: &str, limit: usize) -> Result<Option<MatrixTier>, MatrixRecordError> {
        self.active_generation(id)?
            .map(|gen| self.load_generation(id, &gen, limit))
            .transpose()
    }
    pub fn load_generation(&self, id: &str, gen: &str, limit: usize) -> Result<MatrixTier, MatrixRecordError> {
        let meta = self
            .storage
            .row_store()
            .query(
                "matrix_generations",
                Some(&generation("matrix_generations", id, gen)),
                &[],
                Some(1),
                None,
            )?
            .into_iter()
            .next()
            .ok_or_else(|| corrupt("missing completed generation metadata"))?;
        if string(&meta.values, "phase")? != "ready" {
            return Err(corrupt("missing completed generation metadata"));
        }
        let count = integer(&meta.values, "cell_count")?;
        if count < 0 || count as usize > limit {
            return Err(MatrixRecordError::WorkingSetLimit(
                "stored matrix cell budget exceeded".into(),
            ));
        }
        let mut tier = MatrixTier::new();
        tier.live_row_count = integer(&meta.values, "live_row_count")?;
        tier.last_hlc = watermark(&meta.values, "last")?;
        tier.temporal_watermark_hlc = watermark(&meta.values, "temporal")?;
        tier.decayed_as_of_ms = integer(&meta.values, "decayed_as_of_ms")?;
        let mut offset = 0;
        let mut last_cell_id: Option<String> = None;
        while offset < count as usize {
            let mut predicate = generation("matrix_cells", id, gen);
            if let Some(cursor) = &last_cell_id {
                predicate = StoragePredicate::And(vec![
                    predicate,
                    StoragePredicate::Gt(Column::new("matrix_cells", "cell_id"), text(cursor)),
                ]);
            }
            let rows = self.storage.row_store().query(
                "matrix_cells",
                Some(&predicate),
                &[OrderClause::ascending(Column::new(
                    "matrix_cells",
                    "cell_id",
                ))],
                Some(BATCH_SIZE),
                None,
            )?;
            if rows.is_empty() {
                return Err(corrupt("truncated matrix generation"));
            }
            offset += rows.len();
            last_cell_id = Some(string(&rows.last().unwrap().values, "cell_id")?);
            for row in rows {
                let v = &row.values;
                let count = match row.get("count") {
                    Some(TypedValue::Int(n)) => Some(*n),
                    Some(TypedValue::Null) => None,
                    _ => return Err(corrupt("invalid count")),
                };
                let decay = match row.get("decayed") {
                    Some(TypedValue::Float(d)) if d.is_finite() => Some(*d),
                    Some(TypedValue::Null) | None => None,
                    _ => return Err(corrupt("invalid decay")),
                };
                match string(v, "family")?.as_str() {
                    "f" => {
                        let bit = string(v, "a_value")?
                            .parse::<u8>()
                            .map_err(|_| corrupt("invalid field bit"))?;
                        if bit >= 64 {
                            return Err(corrupt("invalid field bit"));
                        }
                        tier.field_presence.insert(
                            MatrixFieldCell::new(string(v, "a_field")?, bit),
                            count.ok_or_else(|| corrupt("missing F count"))?,
                        );
                    }
                    "o" => {
                        let key = MatrixCoOccurKey::new(coord(v, "a")?, coord(v, "b")?);
                        if let Some(n) = count {
                            tier.co_occurrence.insert(key.clone(), n);
                        }
                        if let Some(d) = decay {
                            tier.co_occurrence_decayed.insert(key, d);
                        }
                    }
                    "t" => {
                        let lag = integer(v, "lag")?;
                        if lag < 0 || lag > u32::MAX as i64 {
                            return Err(corrupt("invalid lag"));
                        }
                        let key = MatrixTemporalKey {
                            source: coord(v, "a")?,
                            target: coord(v, "b")?,
                            lag_bucket: lag as u32,
                        };
                        if let Some(n) = count {
                            tier.temporal_causality.insert(key.clone(), n);
                        }
                        if let Some(d) = decay {
                            tier.temporal_causality_decayed.insert(key, d);
                        }
                    }
                    _ => return Err(corrupt("unknown matrix cell family")),
                }
            }
        }
        if offset != count as usize {
            return Err(corrupt("matrix count mismatch"));
        }
        Ok(tier)
    }
}
