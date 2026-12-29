// temporal_compression.rs
//
// Hierarchical temporal compression per cookbook § 8.14.

mod temporal_compression_impl;
mod temporal_window;
mod temporal_window_impl;
mod window_level;
mod window_level_impl;

pub use temporal_window::TemporalWindow;
pub use window_level::WindowLevel;

pub struct TemporalCompression;

#[cfg(test)]
use substrate_types::fingerprint256::Fingerprint256;
#[cfg(test)]
use substrate_types::hlc::HLC;

#[cfg(test)]
mod tests {
    use super::*;

    fn hlc(t: i64) -> HLC { HLC::new(t, 0, 1) }
    fn fp(b0: u64, b1: u64) -> Fingerprint256 { Fingerprint256::new(b0, b1, 0, 0) }

    #[test]
    fn compress_empty() {
        let w = TemporalCompression::compress(&[], hlc(0), hlc(100), WindowLevel::Hour);
        assert_eq!(w.fingerprint, Fingerprint256::ZERO);
        assert_eq!(w.row_count, 0);
        assert_eq!(w.level, WindowLevel::Hour);
    }

    #[test]
    fn compress_unions() {
        let w = TemporalCompression::compress(&[fp(0xFF00, 0), fp(0x00FF, 0), fp(0, 1)], hlc(0), hlc(3_600_000), WindowLevel::Hour);
        assert_eq!(w.fingerprint, fp(0xFFFF, 1));
        assert_eq!(w.row_count, 3);
        assert_eq!(w.start_hlc, hlc(0));
        assert_eq!(w.end_hlc, hlc(3_600_000));
    }

    #[test]
    fn rollup_empty() {
        let w = TemporalCompression::rollup(&[], WindowLevel::Day);
        assert_eq!(w, TemporalWindow::empty(WindowLevel::Day));
    }

    #[test]
    fn rollup_aggregates() {
        let w1 = TemporalCompression::compress(&[fp(0xF0, 0)], hlc(10), hlc(20), WindowLevel::Hour);
        let w2 = TemporalCompression::compress(&[fp(0x0F, 0), fp(0x100, 0)], hlc(5), hlc(40), WindowLevel::Hour);
        let rolled = TemporalCompression::rollup(&[w1, w2], WindowLevel::Day);
        assert_eq!(rolled.fingerprint, fp(0x1FF, 0));
        assert_eq!(rolled.row_count, 3);
        assert_eq!(rolled.start_hlc, hlc(5));
        assert_eq!(rolled.end_hlc, hlc(40));
        assert_eq!(rolled.level, WindowLevel::Day);
    }

    #[test]
    fn rollup_commutative() {
        let w1 = TemporalCompression::compress(&[fp(0xF0, 0)], hlc(10), hlc(20), WindowLevel::Hour);
        let w2 = TemporalCompression::compress(&[fp(0x0F, 0)], hlc(5), hlc(40), WindowLevel::Hour);
        let w3 = TemporalCompression::compress(&[fp(0, 1)], hlc(50), hlc(60), WindowLevel::Hour);
        let a = TemporalCompression::rollup(&[w1, w2, w3], WindowLevel::Day);
        let b = TemporalCompression::rollup(&[w3, w1, w2], WindowLevel::Day);
        assert_eq!(a, b);
    }

    #[test]
    fn cascade_buckets_hours_into_day() {
        let h1 = TemporalCompression::compress(&[fp(0xF0, 0)], hlc(0), hlc(3000), WindowLevel::Hour);
        let h2 = TemporalCompression::compress(&[fp(0x0F, 0)], hlc(3_600_000), hlc(3_700_000), WindowLevel::Hour);
        let by_level = TemporalCompression::cascade_rollup(vec![h1, h2], WindowLevel::Day);
        assert_eq!(by_level.get(&WindowLevel::Hour).map(Vec::len), Some(2));
        let days = by_level.get(&WindowLevel::Day).cloned().unwrap_or_default();
        assert_eq!(days.len(), 1);
        assert_eq!(days.first().map(|w| w.fingerprint), Some(fp(0xFF, 0)));
        assert_eq!(days.first().map(|w| w.row_count), Some(2));
    }
}
