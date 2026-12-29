pub fn lora_element_count(shape: &[usize]) -> Option<usize> {
    shape.iter().copied().try_fold(1usize, |count, dimension| {
        count.checked_mul(dimension).filter(|&product| isize::try_from(product).is_ok())
    })
}
