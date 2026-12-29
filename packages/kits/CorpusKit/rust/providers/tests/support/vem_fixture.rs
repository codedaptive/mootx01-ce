use serde::Deserialize;

use crate::source::Source;

#[derive(Deserialize)]
pub(crate) struct Fixture {
    pub(crate) source: Source,
    pub(crate) texts: Vec<String>,
    pub(crate) planes_f16_bits: Vec<[Vec<u16>; 3]>,
    pub(crate) mask_f16_bits: Vec<Vec<u16>>,
    pub(crate) pooled_f32_bits: Vec<Vec<u32>>,
}

pub(crate) fn vem_fixture() -> Fixture {
    serde_json::from_str(include_str!("../fixtures/vem_minilm_l6_mean_three_plane.json"))
        .expect("the VEM reference fixture must be valid JSON")
}
