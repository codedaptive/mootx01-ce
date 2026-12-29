mod decode_json_whole_number;
mod json_whole_number_error;
mod display_for_json_whole_number_error;
mod error_for_json_whole_number_error;

pub use decode_json_whole_number::decode_json_whole_number;
pub use json_whole_number_error::JsonWholeNumberError;

#[cfg(test)]
mod tests;
