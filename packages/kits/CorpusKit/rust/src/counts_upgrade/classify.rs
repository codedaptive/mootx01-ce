// classify.rs: `classify`, the ownership class and reason of one counts frame.

use super::{validate, CorpusCountsUpgradeClassification, CorpusCountsUpgradeReason, LSA, RI};

pub(super) fn classify(
    model: &str,
    version: &str,
    bytes: &[u8],
) -> (CorpusCountsUpgradeClassification, CorpusCountsUpgradeReason) {
    use CorpusCountsUpgradeClassification as C;
    use CorpusCountsUpgradeReason as R;
    let preserved = |reason| (C::Preserved, reason);
    if matches!(model, RI | LSA) && version == "1.1.0" {
        return preserved(R::CurrentGeneration);
    }
    if !matches!(model, RI | LSA) || version != "1.0.0" {
        return preserved(R::UnsupportedIdentity);
    }
    if bytes.is_empty() {
        return preserved(R::Sentinel);
    }
    let magic = if model == RI { b"RICT" } else { b"LSAC" };
    if bytes.len() < 5 {
        return preserved(R::MalformedFrame);
    }
    if &bytes[..4] != magic || bytes[4] != 1 {
        return preserved(R::UnsupportedFormat);
    }
    match validate(&bytes[5..], model, version) {
        Ok(()) if model == RI => (C::OwnedRetiredRI, R::StockRetiredRI),
        Ok(()) => (C::OwnedRetiredLSA, R::StockRetiredLSA),
        Err(reason) => preserved(reason),
    }
}
