use super::ContentKind;

impl ContentKind {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a raw i64. Returns `Prose` for unrecognised raw
    /// values — prose is the neutral default kind for unstructured
    /// text.
    pub fn from_raw(v: i64) -> ContentKind {
        match v {
            0 => ContentKind::Prose,
            1 => ContentKind::Code,
            2 => ContentKind::Transcript,
            3 => ContentKind::List,
            4 => ContentKind::StructuredJson,
            5 => ContentKind::ImageCaption,
            6 => ContentKind::FingerprintOnly,
            7 => ContentKind::Dataset,
            _ => ContentKind::Prose,
        }
    }
}
