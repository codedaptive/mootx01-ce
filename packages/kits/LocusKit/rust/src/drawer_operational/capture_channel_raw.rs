use super::CaptureChannel;

impl CaptureChannel {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a raw i64. Returns `Typed` for unrecognised raw
    /// values — typed input is the neutral default channel for content
    /// of unknown origin.
    pub fn from_raw(v: i64) -> CaptureChannel {
        match v {
            0 => CaptureChannel::Typed,
            1 => CaptureChannel::Voiced,
            2 => CaptureChannel::Ocr,
            3 => CaptureChannel::ImportedFile,
            4 => CaptureChannel::Sensor,
            5 => CaptureChannel::Actuator,
            _ => CaptureChannel::Typed,
        }
    }
}
