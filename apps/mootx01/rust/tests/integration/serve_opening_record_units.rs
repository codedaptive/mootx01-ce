extern crate sqlcipher;

use aria_mcp::server::RuntimeEstate;
use corpus_kit::encoder::PlacementUnit;
use genius_locus_kit::{EncoderComputeUnits, EstateCatalog};
use mootx01_cli::commands::serve::{runtime_estate_for_record, EstateOpenError};
use mootx01_cli::core::estate_open::catalog;
use persistence_kit::ResidencyHint;

#[test]
fn runtime_estate_for_record_uses_transient_encoder_units() {
    struct ConfigurationOverride;
    impl Drop for ConfigurationOverride {
        fn drop(&mut self) {
            EstateCatalog::set_configuration_directory_override(None);
        }
    }

    let scratch = tempfile::tempdir().unwrap();
    EstateCatalog::set_configuration_directory_override(Some(scratch.path().join("configuration")));
    let _override = ConfigurationOverride;
    EstateCatalog::create().unwrap();

    let directory = scratch.path().join("estate");
    std::fs::create_dir(&directory).unwrap();
    std::fs::write(
        directory.join("config.json"),
        r#"{"encoder":{"compute_unit":"gpu","bulk_compute_unit":"cpu"}}"#,
    ).unwrap();
    let selected = catalog(Some(directory.to_str().unwrap())).unwrap();
    let opening = match runtime_estate_for_record(selected.active(), ResidencyHint::RamResident) {
        Ok(RuntimeEstate::Sqlite { opening, .. }) => opening,
        Ok(_) => panic!("expected SQLite estate"),
        Err(EstateOpenError::PreEncryptionOrphan(text) | EstateOpenError::Posture(text)) => {
            panic!("estate opening refused: {text}")
        }
        Err(EstateOpenError::PostureMismatch(mismatch)) => panic!("estate opening refused: {mismatch}"),
    };
    assert_eq!(
        opening.encoder_compute_units,
        EncoderComputeUnits { compute: PlacementUnit::Gpu, bulk: PlacementUnit::Cpu },
    );
}
