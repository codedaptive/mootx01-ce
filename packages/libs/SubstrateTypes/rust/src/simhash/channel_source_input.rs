/// Block 3 input (cookbook § 3.5): 64 bits assembled as
///   bits 0..6    provenance channel (6 bits)
///   bits 6..12   source_type (6 bits)
///   bits 12..18  capture_channel (6 bits)
///   bits 18..24  sensitivity (6 bits)
///   bits 24..32  estate-uuid hash (8 bits)
///   bits 32..64  stream-source bitset for AmbientSamples (32 bits;
///                zero for non-AmbientSample nouns)
pub fn channel_source_input(
    channel: u8,
    source_type: u8,
    capture_channel: u8,
    sensitivity: u8,
    estate_uuid_hash: u8,
    stream_source_bitset: u32,
) -> Vec<u64> {
    let mut w: u64 = 0;
    w |= (channel & 0x3F) as u64;
    w |= ((source_type & 0x3F) as u64) << 6;
    w |= ((capture_channel & 0x3F) as u64) << 12;
    w |= ((sensitivity & 0x3F) as u64) << 18;
    w |= (estate_uuid_hash as u64) << 24;
    w |= (stream_source_bitset as u64) << 32;
    vec![w]
}
