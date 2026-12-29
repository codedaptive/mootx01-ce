// matrix/matrix/matrix_tier/counts.rs — the tier's constants, constructor and
// correlation reads (C and field fit).
use crate::matrix::{MatrixFieldCell, MatrixTier, MatrixValueCoord};

impl MatrixTier {
    /// Log-spaced lag bucket boundaries in minutes (cookbook §6.4).
    pub const LAG_BUCKETS: &'static [u32] = &[1, 2, 4, 8, 16, 32, 64, 128];

    /// Window cap on T pairs in minutes (cookbook §6.4).
    pub const TEMPORAL_WINDOW_MINUTES: u32 = 256;

    pub fn new() -> Self {
        Self::default()
    }

    /// C[field, bit] = F[field, bit] / N_rows.
    pub fn correlation(&self, cell: &MatrixFieldCell) -> f64 {
        if self.live_row_count <= 0 {
            return 0.0;
        }
        let count = *self.field_presence.get(cell).unwrap_or(&0);
        count as f64 / self.live_row_count as f64
    }

    /// Field fit: the correlation mass of the field values a CANDIDATE shares
    /// with the query anchor. For each bitmap field both carry, the bits set
    /// in BOTH bitmaps are the shared values; the score sums C[field, bit]
    /// over those cells (f64 accumulation, one narrowing to f32). 0 when
    /// either list is empty, no field is shared, the shared fields carry
    /// non-bitmap values, or the tier has no live rows.
    pub fn field_fit(&self, query_coords: &[MatrixValueCoord], candidate_coords: &[MatrixValueCoord]) -> f32 {
        use crate::audit::UnifiedAuditValue;
        if self.live_row_count <= 0 || query_coords.is_empty() || candidate_coords.is_empty() {
            return 0.0;
        }
        let mut candidate_bits: std::collections::HashMap<&str, u64> = std::collections::HashMap::new();
        for coord in candidate_coords {
            if let UnifiedAuditValue::Bitmap(bitmap) = coord.value {
                if bitmap != 0 { *candidate_bits.entry(coord.field_path.as_str()).or_insert(0) |= bitmap; }
            }
        }
        let mut sum: f64 = 0.0;
        for coord in query_coords {
            let UnifiedAuditValue::Bitmap(bitmap) = coord.value else { continue };
            let Some(theirs) = candidate_bits.get(coord.field_path.as_str()) else { continue };
            let mut b = bitmap & theirs;
            while b != 0 {
                let bit_pos = b.trailing_zeros() as u8;
                sum += self.correlation(&MatrixFieldCell::new(coord.field_path.clone(), bit_pos));
                b &= b.wrapping_sub(1);
            }
        }
        sum as f32
    }
}
