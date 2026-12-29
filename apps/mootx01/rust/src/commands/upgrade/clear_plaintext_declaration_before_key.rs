use genius_locus_kit::{EstateCatalog, EstateDeclarationClearError, EstateOpenPosture, EstateRecord};

use super::StepCause;
use crate::commands::requested_posture::refusal_line;

pub(super) fn clear_plaintext_declaration_before_key(record: &EstateRecord) -> Result<bool, StepCause> {
    let catalog = EstateCatalog::load().map_err(StepCause::owner_display)?;
    EstateOpenPosture::clear_plaintext_declaration(&catalog, record).map_err(|error| match error {
        EstateDeclarationClearError::Catalog(cause) => StepCause::owner_display(cause),
        EstateDeclarationClearError::Contradicted(mismatch) => StepCause::refused(refusal_line("upgrade", &mismatch)),
    })
}
