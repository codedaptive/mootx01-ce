// codechi:test zit
use std::collections::BTreeMap;
use crate::v2::recall_lens::{V2RecallLensOperation, V2RecallLensRequest, V2RecallLensValue};
use super::string_boolean::string_boolean;

#[test]
fn string_boolean_is_case_sensitive_and_uses_the_default_when_absent() {
    let mut request = V2RecallLensRequest {
        operation: V2RecallLensOperation::LensKeystones,
        estate_id: None,
        values: BTreeMap::new(),
    };
    assert_eq!(string_boolean(&request, "keystoneOnly", true), Ok(true));
    request.values.insert("keystoneOnly".into(), V2RecallLensValue::String("false".into()));
    assert_eq!(string_boolean(&request, "keystoneOnly", true), Ok(false));
    request.values.insert("keystoneOnly".into(), V2RecallLensValue::String("True".into()));
    assert_eq!(string_boolean(&request, "keystoneOnly", false), Err(()));
}
