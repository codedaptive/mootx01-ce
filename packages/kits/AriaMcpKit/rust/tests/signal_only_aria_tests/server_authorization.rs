// codechi:test rit
//! Server authorization on the selected-signal service: a private wing and a
//! denied individual source are excluded and do not leak.

use std::sync::Arc;

use aria_mcp::v2::lens_lower::{project_data, CoordinatorRecallLensLower};
use aria_mcp::v2::recall_lens::{
    V2RecallLensAdmission, V2RecallLensAuthority, V2RecallLensOperation, V2RecallLensService,
};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use serde_json::{json, Value};
use uuid::Uuid;

use super::support::{arguments, assert_receipt, decode, seed, Seed, NOW};

struct Authority(V2RecallLensAdmission);

impl V2RecallLensAuthority for Authority {
    fn admit(
        &self,
        operation: V2RecallLensOperation,
        requested: Option<Uuid>,
    ) -> Result<V2RecallLensAdmission, ()> {
        assert_eq!(operation, V2RecallLensOperation::RecallShaped);
        assert!(requested.is_none() || requested == Some(self.0.estate_id));
        Ok(self.0.clone())
    }

    fn revalidate(&self, admission: &V2RecallLensAdmission) -> Result<(), ()> {
        assert_eq!(admission, &self.0);
        Ok(())
    }
}

fn authorized_data(seed: &Seed, authorization: Vec<Filter>, args: Value) -> Value {
    let mut authorization_frame = RecallFrame::new(authorization);
    authorization_frame.hydration_level = HydrationLevel::Full;
    let admission = V2RecallLensAdmission {
        estate_id: seed.registry.default.estate_id,
        estate_handle: seed.registry.default.handle.clone(),
        caller_binding: "p01-native-caller".into(),
        authorization_generation: "p01-native-authorization".into(),
        authorization_frame,
        now_millis: NOW + 1,
    };
    let lower = CoordinatorRecallLensLower::new(Arc::clone(&seed.registry.default.coord), Vec::new());
    let service = V2RecallLensService::new(Authority(admission), lower);
    let result = service
        .execute(decode(args).expect("selected request"))
        .expect("authorization-aware selected-signal service");
    project_data(&result).expect("public selected-signal projection")
}

fn item_ids(data: &Value) -> Vec<&str> {
    data["items"]
        .as_array()
        .expect("selected items")
        .iter()
        .map(|row| row["id"].as_str().expect("source id"))
        .collect()
}

#[test]
fn server_authorization_excludes_private_wing_and_denied_individual_source() {
    let seed = seed();
    let private = seed
        .fixture
        .sources
        .iter()
        .find(|source| source.key == "out-of-scope")
        .unwrap();
    let denied = seed
        .fixture
        .sources
        .iter()
        .find(|source| source.key == "lexical-decoy")
        .unwrap();
    let private_id = &seed.ids[&private.key];
    let denied_id = &seed.ids[&denied.key];

    // Both denied records really exist in the native index. A disconnected
    // corpus or permanently empty adapter cannot satisfy the exclusion check.
    let unrestricted = authorized_data(&seed, vec![], arguments(&seed, Some(&private.text), None));
    assert_receipt(&unrestricted, &seed.fixture.model);
    let unrestricted_ids = item_ids(&unrestricted);
    assert!(unrestricted_ids.contains(&private_id.as_str()));
    assert!(unrestricted_ids.contains(&denied_id.as_str()));

    let authorization = vec![Filter::All(vec![
        Filter::InWing("Engineering".into()),
        Filter::Not(Box::new(Filter::ContentMatches(denied.text.clone()))),
    ])];
    let authorized = authorized_data(
        &seed,
        authorization.clone(),
        arguments(&seed, Some(&private.text), None),
    );
    let authorized_ids = item_ids(&authorized);
    assert!(
        !authorized_ids.is_empty(),
        "authorization must preserve eligible source evidence"
    );
    assert!(!authorized_ids.contains(&private_id.as_str()));
    assert!(!authorized_ids.contains(&denied_id.as_str()));
    let encoded = serde_json::to_string(&authorized).expect("response JSON");
    for withheld in [private_id, denied_id, &private.text, &denied.text] {
        assert!(
            !encoded.contains(withheld),
            "denied source must not leak through another response field"
        );
    }

    let broadened = authorized_data(
        &seed,
        authorization,
        arguments(&seed, Some(&private.text), Some("Private")),
    );
    assert_eq!(
        broadened["items"],
        json!([]),
        "request wing intersects server authorization"
    );
}
