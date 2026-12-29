// The decoder that reads the calibration out of a legacy matrix snapshot blob.

use genius_locus_kit::matrix::{MatrixCalibrationBucket, MatrixCalibrationCurve, MatrixCalibrationRegistry, MatrixRecordError};

use super::failure::failure;

/// Skip disposable count sections without constructing another matrix. This
/// decoder is confined to the floor-selected migration crate; no legacy writer.
pub fn decode_legacy_calibration(bytes: &[u8]) -> Result<MatrixCalibrationRegistry, MatrixRecordError> {
    struct Reader<'a> {
        bytes: &'a [u8],
        pos: usize,
    }
    impl<'a> Reader<'a> {
        fn take(&mut self, n: usize) -> Result<&'a [u8], MatrixRecordError> {
            let end = self
                .pos
                .checked_add(n)
                .filter(|n| *n <= self.bytes.len())
                .ok_or_else(|| failure("truncated legacy payload"))?;
            let out = &self.bytes[self.pos..end];
            self.pos = end;
            Ok(out)
        }
        fn u32(&mut self) -> Result<u32, MatrixRecordError> {
            Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
        }
        fn string(&mut self) -> Result<String, MatrixRecordError> {
            let n = self.u32()? as usize;
            String::from_utf8(self.take(n)?.to_vec()).map_err(failure)
        }
        fn coord(&mut self) -> Result<(), MatrixRecordError> {
            let n = self.u32()? as usize;
            self.take(n)?;
            match self.take(1)?[0] {
                0 => {}
                1 | 2 => {
                    self.take(8)?;
                }
                3 | 4 => {
                    let n = self.u32()? as usize;
                    self.take(n)?;
                }
                _ => return Err(failure("invalid legacy value tag")),
            }
            Ok(())
        }
    }
    let mut r = Reader { bytes, pos: 0 };
    let version = r.u32()?;
    if version != 1 && version != 2 {
        return Err(failure("unsupported legacy schema"));
    }
    r.take(40)?; // snapshot HLC, live count, tier HLC
    for _ in 0..r.u32()? {
        let n = r.u32()? as usize;
        r.take(n)?;
        r.take(9)?;
    }
    for _ in 0..r.u32()? {
        r.coord()?;
        r.coord()?;
        r.take(8)?;
    }
    for _ in 0..r.u32()? {
        r.coord()?;
        r.coord()?;
        r.take(12)?;
    }
    let mut registry = MatrixCalibrationRegistry::default();
    for _ in 0..r.u32()? {
        let model = r.string()?;
        if r.u32()? != 20 || registry.curves.contains_key(&model) {
            return Err(failure("invalid calibration curve"));
        }
        let mut buckets = Vec::with_capacity(20);
        for _ in 0..20 {
            let count = r.u32()? as i32;
            let rate = f32::from_bits(r.u32()?);
            if count < 0 || !rate.is_finite() || !(0.0..=1.0).contains(&rate) {
                return Err(failure("invalid calibration bucket"));
            }
            buckets.push(MatrixCalibrationBucket {
                count,
                success_rate: rate,
            });
        }
        registry
            .curves
            .insert(model, MatrixCalibrationCurve { buckets });
    }
    r.take(16)?; // temporal cursor
    if version == 2 {
        for _ in 0..r.u32()? {
            let model = r.string()?;
            let time = f64::from_le_bytes(r.take(8)?.try_into().unwrap());
            if !time.is_finite()
                || !registry.curves.contains_key(&model)
                || registry.update_timestamps.insert(model, time).is_some()
            {
                return Err(failure("invalid calibration timestamp"));
            }
        }
    }
    if r.pos != bytes.len() {
        return Err(failure("trailing legacy payload"));
    }
    Ok(registry)
}
