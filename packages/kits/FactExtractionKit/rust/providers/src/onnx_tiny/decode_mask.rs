pub(super) fn decode_mask(position: usize, maximum: usize) -> Vec<i32> {
    (0..maximum).map(|slot| i32::from(slot < position)).collect()
}

#[cfg(test)]
#[path = "decode_mask_tests.rs"]
mod tests;
