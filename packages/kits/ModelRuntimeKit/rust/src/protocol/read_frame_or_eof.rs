use std::io::Read;
use serde::Deserialize;
use super::{read_frame_or_fault, FrameFault};

/// Worker-side variant: a clean EOF before the next length prefix means the
/// host closed stdin and the resident process should release its model.
pub fn read_frame_or_eof<T: for<'de> Deserialize<'de>>(
    reader: &mut impl Read,
) -> Result<Option<T>, String> {
    read_frame_or_fault(reader).map_err(FrameFault::into_message)
}
