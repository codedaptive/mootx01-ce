//! A `targetKind` argument as a LocusKit `ContentKind`.

use locus_kit::drawer_operational::ContentKind;

pub(super) fn content_kind(value: &str) -> Result<ContentKind, ()> {
    match value {
        "prose" => Ok(ContentKind::Prose),
        "code" => Ok(ContentKind::Code),
        "transcript" => Ok(ContentKind::Transcript),
        "list" => Ok(ContentKind::List),
        "structuredJSON" => Ok(ContentKind::StructuredJson),
        "imageCaption" => Ok(ContentKind::ImageCaption),
        "fingerprintOnly" => Ok(ContentKind::FingerprintOnly),
        "dataset" => Ok(ContentKind::Dataset),
        _ => Err(()),
    }
}
