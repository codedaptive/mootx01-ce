/// Current basis-blob format version, shared by every provider's basis AND
/// counts frame. Bumped only when the byte layout of any provider's payload
/// changes incompatibly.
///
/// Version 2 layout. The distributional pooling fit travels in the blob: RI and
/// PPMI bases carry an IDF table (String→f32 map) and a corpus-mean direction
/// (f32 array); the NMF basis carries reduced-column IDF weights and a corpus-mean
/// direction; RI and PPMI counts carry the document count and per-term document
/// frequencies the fit is derived from. The LSA payload has no pooling fit; it
/// shares the version byte because the constant is one per codec.
///
/// A reader that meets any other version returns
/// `BasisCodecError::UnsupportedVersion` naming both versions. The open
/// path (`Corpus::build_slot`) compares the persisted frame against the
/// frame the current provider writes and treats a mismatch as "no basis"
/// so the estate retrains instead of serving vectors pooled under another format version.
pub const BASIS_FORMAT_VERSION: u8 = 2;
