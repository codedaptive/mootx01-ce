// matrix/record_store/matrix_record_store/calibration.rs — saves, loads and
// records calibration curves.
use persistence_kit::*;

use super::MatrixRecordStore;
use crate::matrix::record_store::calibration_rows::{decode_curves, write_curve};
use crate::matrix::record_store::helpers::{corrupt, estate, text};
use crate::matrix::record_store::serializable_transaction::serializable_transaction;
use crate::matrix::record_store::{MatrixRecordError, BATCH_SIZE};
use crate::matrix::{MatrixCalibrationCurve, MatrixCalibrationOutcome, MatrixCalibrationRegistry};

impl MatrixRecordStore {
    pub fn save_calibration(
        &self,
        id: &str,
        registry: &MatrixCalibrationRegistry,
        model: &str,
    ) -> Result<(), MatrixRecordError> {
        let Some(curve) = registry.curves.get(model) else {
            return Ok(());
        };
        serializable_transaction(self.storage.as_ref(), &mut |tx| {
            write_curve(
                tx.row_store().as_ref(),
                id,
                model,
                curve,
                registry.update_timestamps.get(model).copied(),
            )
        })
    }
    pub fn load_calibration(&self, id: &str) -> Result<MatrixCalibrationRegistry, MatrixRecordError> {
        let mut rows = Vec::new();
        let mut offset = 0;
        loop {
            let page = self.storage.row_store().query(
                "matrix_calibration",
                Some(&estate("matrix_calibration", id)),
                &[
                    OrderClause::ascending(Column::new("matrix_calibration", "model_id")),
                    OrderClause::ascending(Column::new("matrix_calibration", "bucket")),
                ],
                Some(BATCH_SIZE),
                Some(offset),
            )?;
            let n = page.len();
            rows.extend(page);
            offset += n;
            if n < BATCH_SIZE {
                break;
            }
        }
        decode_curves(&rows)
    }
    pub fn record_calibration(
        &self,
        id: &str,
        model: &str,
        confidence: f32,
        outcome: MatrixCalibrationOutcome,
        now_seconds: f64,
    ) -> Result<MatrixCalibrationCurve, MatrixRecordError> {
        if !confidence.is_finite() {
            return Err(corrupt("nonfinite confidence"));
        }
        if !now_seconds.is_finite() {
            return Err(corrupt("invalid calibration curve or timestamp"));
        }
        let mut answer = MatrixCalibrationCurve::new();
        serializable_transaction(self.storage.as_ref(), &mut |tx| {
            let rows = tx.row_store().query(
                "matrix_calibration",
                Some(&StoragePredicate::And(vec![
                    estate("matrix_calibration", id),
                    StoragePredicate::Eq(
                        Column::new("matrix_calibration", "model_id"),
                        text(model),
                    ),
                ])),
                &[],
                Some(21),
                None,
            )?;
            let mut registry = decode_curves(&rows)?;
            if registry
                .curves
                .values()
                .any(|c| c.buckets.iter().any(|b| b.count == i32::MAX))
            {
                return Err(corrupt("invalid calibration record"));
            }
            registry.record_with_decay(model, confidence, outcome, now_seconds, 30.0);
            answer = registry.curves[model].clone();
            write_curve(
                tx.row_store().as_ref(),
                id,
                model,
                &answer,
                Some(now_seconds),
            )
        })?;
        Ok(answer)
    }
}
