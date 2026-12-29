use half::f16;

pub fn lora_scale(bits: &[u16], alpha: f64, rank: u32) -> Vec<u16> {
    let scale = alpha as f32 / rank as f32;
    bits.iter().map(|bits| f16::from_f32(f16::from_bits(*bits).to_f32() * scale).to_bits()).collect()
}
