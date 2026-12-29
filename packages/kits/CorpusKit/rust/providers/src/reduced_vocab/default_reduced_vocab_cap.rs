/// Default reduced-vocabulary cap K.
/// Dense SVD cost scales as ~K²·numDocs; 512 keeps a large-corpus reindex
/// in the seconds range while far exceeding the provider's rank (LSA 64).
pub const DEFAULT_REDUCED_VOCAB_CAP: usize = 512;
