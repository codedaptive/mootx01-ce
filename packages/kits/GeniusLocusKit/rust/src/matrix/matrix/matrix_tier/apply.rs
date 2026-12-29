// matrix/matrix/matrix_tier/apply.rs — signed updates of F, O and T cells and
// the lag-bucket lookup.
use substrate_types::hlc::HLC;

use super::add_signed::add_signed;
use crate::audit::UnifiedAuditValue;
use crate::matrix::{MatrixCoOccurKey, MatrixFieldCell, MatrixTemporalKey, MatrixTier, MatrixValueCoord};

impl MatrixTier {
    /// Apply one captured row's fingerprint. F is updated per set bit; O is
    /// updated for every distinct coordinate pair from the row's contributing
    /// fields.
    pub fn apply_capture(
        &mut self,
        bitmap_fields: &[(String, u64)],
        value_fields: &[MatrixValueCoord],
        hlc: HLC,
        delta: i64,
    ) {
        // F: walk every set bit.
        for (path, bitmap) in bitmap_fields {
            let mut b = *bitmap;
            while b != 0 {
                let bit_pos = b.trailing_zeros() as u8;
                let cell = MatrixFieldCell::new(path.clone(), bit_pos);
                add_signed(&mut self.field_presence, cell, delta);
                b &= b.wrapping_sub(1);
            }
        }

        // O: co-occurrence over the row's (field, value) coordinates.
        let mut coords: Vec<MatrixValueCoord> = value_fields.to_vec();
        coords.reserve(value_fields.len() + bitmap_fields.len());
        for (path, bm) in bitmap_fields {
            if *bm != 0 {
                coords.push(MatrixValueCoord::new(
                    path.clone(),
                    UnifiedAuditValue::Bitmap(*bm),
                ));
            }
        }
        if coords.len() >= 2 {
            for i in 0..(coords.len() - 1) {
                for j in (i + 1)..coords.len() {
                    let key = MatrixCoOccurKey::new(coords[i].clone(), coords[j].clone());
                    add_signed(&mut self.co_occurrence, key, delta);
                }
            }
        }

        self.live_row_count = (self.live_row_count + delta).max(0);
        if hlc > self.last_hlc {
            self.last_hlc = hlc;
        }
    }

    /// Update one cell of the temporal matrix.
    pub fn apply_temporal_event(
        &mut self,
        source: MatrixValueCoord,
        target: MatrixValueCoord,
        delta_minutes: u32,
        delta: i64,
    ) {
        if delta_minutes == 0 || delta_minutes > Self::TEMPORAL_WINDOW_MINUTES {
            return;
        }
        let bucket = Self::lag_bucket_for_minutes(delta_minutes);
        let key = MatrixTemporalKey {
            source,
            target,
            lag_bucket: bucket,
        };
        add_signed(&mut self.temporal_causality, key, delta);
    }

    pub fn lag_bucket_for_minutes(minutes: u32) -> u32 {
        for b in Self::LAG_BUCKETS {
            if minutes <= *b {
                return *b;
            }
        }
        *Self::LAG_BUCKETS.last().unwrap_or(&128)
    }
}
