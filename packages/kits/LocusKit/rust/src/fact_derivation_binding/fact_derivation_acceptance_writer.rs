use super::*;

pub type FactDerivationAcceptanceWriter<'a> = dyn FnMut(
    &dyn RowStore, &FactDerivationSourceGuard
) -> Result<FactDerivationPublicationDecision, LocusKitError> + 'a;
