// MARK: - ContentKind

/// Content kind — the shape of the drawer's content. Lives in bits 6–11
/// of `Drawer::operational_bitmap` (6 bits, 64 values; 8 used, 56
/// reserved). Per cookbook §2.4.
///
/// AmbientSample rows are `FingerprintOnly` (raw 6, cookbook §2.5). `Dataset`
/// (raw 7) marks dataset handle rows (cookbook §2.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum ContentKind {
    Prose = 0,
    Code = 1,
    Transcript = 2,
    List = 3,
    StructuredJson = 4,
    ImageCaption = 5,
    FingerprintOnly = 6, // AmbientSample rows (cookbook §2.5).
    Dataset = 7,         // Dataset handle rows (cookbook §2.4).
                         // Raw values 8–63 are reserved for future kinds.
}
