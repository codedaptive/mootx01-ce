use crate::scratch::ScratchDir;

pub(crate) fn temp_sqlite_path(label: &str) -> (ScratchDir, String) {
    let scratch = ScratchDir::new(&format!("aria_mcp_persist_{label}"));
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    let path = scratch.join("estate.sqlite").to_string_lossy().into_owned();
    (scratch, path)
}
