// codechi:test rit
//! The typed service revalidates the admission before it releases a result.

use std::sync::Mutex;

use aria_mcp::v2::recall_lens::*;
use serving_lib::JsonValue;
use genius_locus_kit::EstateHandle;
use locus_kit::filter::RecallFrame;
use uuid::Uuid;

use super::support::{arguments, uuid, ESTATE};

#[derive(Default)]
struct Authority {
    calls: Mutex<Vec<V2RecallLensOperation>>,
    reject_release: bool,
}
impl V2RecallLensAuthority for Authority {
    fn admit(
        &self,
        operation: V2RecallLensOperation,
        requested: Option<Uuid>,
    ) -> Result<V2RecallLensAdmission, ()> {
        assert!(requested.is_none() || requested == Some(uuid(ESTATE)));
        self.calls.lock().unwrap().push(operation);
        Ok(V2RecallLensAdmission {
            estate_id: uuid(ESTATE),
            estate_handle: EstateHandle::new([8; 16], 0, 0).unwrap(),
            caller_binding: "caller".to_owned(),
            authorization_generation: "g1".to_owned(),
            authorization_frame: RecallFrame::new(vec![]),
            now_millis: 100,
        })
    }
    fn revalidate(&self, _: &V2RecallLensAdmission) -> Result<(), ()> {
        if self.reject_release {
            Err(())
        } else {
            Ok(())
        }
    }
}

struct Lower;
impl V2RecallLensLower for Lower {
    fn execute(
        &self,
        _: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        Ok(V2RecallLensResult {
            operation: request.operation,
            rows: vec![],
        })
    }
}

#[test]
fn typed_service_revalidates_before_releasing_a_result() {
    let request = V2RecallLensRequest::decode(
        V2RecallLensOperation::RecallVague,
        &arguments([("query", JsonValue::String("uncertain topic".to_owned()))]),
    )
    .unwrap();
    let success = V2RecallLensService::new(Authority::default(), Lower)
        .execute(request.clone())
        .unwrap();
    assert_eq!(success.operation, V2RecallLensOperation::RecallVague);

    let failure = V2RecallLensService::new(
        Authority {
            reject_release: true,
            ..Authority::default()
        },
        Lower,
    )
    .execute(request);
    assert_eq!(
        failure,
        Err(V2RecallLensError::OutcomeUnverified(
            V2RecallLensOperation::RecallVague
        ))
    );
}
