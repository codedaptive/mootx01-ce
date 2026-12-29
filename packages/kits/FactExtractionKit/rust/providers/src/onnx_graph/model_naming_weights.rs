use crate::test_support::onnx_protobuf::delimited;

pub fn model_naming_weights(location: &str) -> Vec<u8> {
    let entry = [delimited(1, b"location"), delimited(2, location.as_bytes())].concat();
    delimited(7, &delimited(5, &delimited(13, &entry)))
}

#[cfg(test)]
#[path = "model_naming_weights_tests.rs"]
mod tests;
