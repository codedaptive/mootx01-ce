use fact_extraction_kit_providers::OnnxTinyPackage;

pub(crate) fn nuextract_model_directory(
    settings_dir: &std::path::Path,
    executable: Option<&std::path::Path>,
) -> Option<std::path::PathBuf> {
    moot_product_identity::installed_share::model_search_dirs("nuextract-tiny-v1.5", settings_dir, executable)
        .into_iter()
        .find(|directory| OnnxTinyPackage::FILE_NAMES.iter().all(|name| directory.join(name).is_file()))
}
