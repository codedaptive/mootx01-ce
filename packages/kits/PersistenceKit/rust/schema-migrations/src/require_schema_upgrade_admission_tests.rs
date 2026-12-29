use crate::{
    mint_schema_upgrade_admission as mint_admission,
    require_schema_upgrade_admission as require_admission, SchemaUpgradeNotAdmitted,
};

#[test]
fn require_schema_upgrade_admission_cases() {
    let admission = mint_admission();
    for (input, expected, message) in [
        (None, Err(SchemaUpgradeNotAdmitted), Some("schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade")),
        (Some(&admission), Ok(mint_admission()), None),
    ] {
        let result = require_admission(input);
        assert_eq!(result, expected, "admission: {input:?}");
        if let Some(message) = message {
            assert_eq!(result.unwrap_err().to_string(), message);
        }
    }
}
