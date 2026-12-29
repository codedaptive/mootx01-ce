use locus_kit::drawer_operational::ContentKind;

use crate::v2::core_memory::V2ContentKind;

pub(super) fn content_kind(value: V2ContentKind) -> ContentKind { match value { V2ContentKind::Prose => ContentKind::Prose, V2ContentKind::Code => ContentKind::Code, V2ContentKind::Transcript => ContentKind::Transcript, V2ContentKind::List => ContentKind::List, V2ContentKind::StructuredJson => ContentKind::StructuredJson, V2ContentKind::ImageCaption => ContentKind::ImageCaption } }
