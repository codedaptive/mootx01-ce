// codechi:test zut
use super::{LoraRefusal, lora_prefill_length};

#[test]
fn prefill_length_is_the_last_axis_of_the_token_input() {
    for shape in [[1, 1024], [-1, 1024]] {
        assert_eq!(lora_prefill_length(&shape), Ok(1024), "{shape:?}");
    }
}

#[test]
fn prefill_length_without_a_fixed_last_axis_is_refused() {
    let rows: [&[i64]; 3] = [&[], &[1, -1], &[1, 0]];
    for shape in rows {
        let read = lora_prefill_length(shape);
        assert!(matches!(&read, Err(LoraRefusal::MalformedBaseManifest { reason }) if reason.starts_with("prefill length ")),
            "{shape:?}: {read:?}");
    }
}
