// feature_extractors/quantize_geohash.rs
//
// `quantize_geohash`.

pub(super) fn quantize_geohash(lat: f64, lon: f64, precision: u32) -> String {
    let scale = 10_f64.powi(precision as i32);
    let lat_bucket = (lat * scale).floor() as i64;
    let lon_bucket = (lon * scale).floor() as i64;
    format!("{},{}", lat_bucket, lon_bucket)
}
