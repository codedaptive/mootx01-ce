/// An installed recall scorer is scoped to one estate and remains lazy until
/// a caller explicitly requests learned compression.
pub fn activate_recall_compression_from_settings(
    handle:&genius_locus_kit::EstateHandle,config_dir:Option<&std::path::Path>) -> bool {
    let owned;
    let dir=match config_dir {Some(dir)=>dir,None=>{
        owned=moot_product_identity::storage::configuration_directory();&owned}};
    if let Some(scorer)=crate::recall_compression_builder::build(dir) {
        crate::recall_token_scorer_registry::activate(*handle,scorer);true
    } else {crate::recall_token_scorer_registry::deactivate(handle);false}
}
