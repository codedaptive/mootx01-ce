use super::connection_secret_of::connection_secret_of;
use crate::estate_registry::EstateOpening;
use crate::server::RuntimeEstate;
use genius_locus_kit::EstateRecord;

#[test]
fn connection_secret_matches_estate_backend() {
    let opening = EstateOpening::TRANSIENT;
    let cases = [
        (
            RuntimeEstate::Postgresql {
                connection_string: "host=h password=secret dbname=x".into(),
                opening: opening.clone(),
            },
            Some("host=h password=secret dbname=x"),
        ),
        (RuntimeEstate::InMemory { opening: opening.clone() }, None),
        (
            RuntimeEstate::Sqlite {
                record: EstateRecord::new("test", "/tmp/test"),
                opening,
                encryption_config: persistence_kit::EstateEncryptionConfig::plaintext(),
            },
            None,
        ),
    ];
    for (estate, expected) in cases {
        assert_eq!(connection_secret_of(&estate).as_deref(), expected, "{estate:?}");
    }
}
