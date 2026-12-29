/// moot_erase_memory: confirmation absent or false.
///
/// In v2 the decoder rejects confirmation:false with invalidParams, so this
/// trigger cannot fire in practice. The check is present for spec completeness.
pub(super) fn hint_for_erase(confirmation: bool) -> Option<String> {
    if !confirmation {
        return Some(
            "Erase requires confirmation:true. \
             Set confirmation to the boolean true to confirm permanent deletion."
            .to_owned(),
        );
    }
    None
}
