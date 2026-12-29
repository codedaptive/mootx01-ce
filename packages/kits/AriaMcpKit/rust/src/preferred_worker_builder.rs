use genius_locus_kit::{EstateCoordinator,EstateHandle,preferred_worker_control::load_preferred_worker_configuration};
pub fn configure(kit:&mut EstateCoordinator,handle:&EstateHandle,directory:&std::path::Path)->Result<(),String> {
    match load_preferred_worker_configuration(directory)? {
        Some(config)=>kit.configure_preferred_worker(handle,config)?,
        None=>kit.clear_preferred_worker_configuration(handle),
    }
    model_runtime_kit::apply_memory_preference(&moot_product_identity::storage::configuration_directory(),
        &crate::process_model_runtime::manager()).map_err(|e|format!("{e:?}"))
}
