// codechi:test zit
use std::ffi::OsString;
use std::time::Duration;
use crate::protocol::{WorkerRequest, WorkerResponse};
use crate::{ModelComputeUnit, ModelLoadState, ModelLoadStatus};
use super::super::{MootAIChild, MootAIChildLimits, MootAIFailure};
use super::test_support::*;

#[test]
fn exchange_on_unit_shares_the_same_key_and_separates_lanes() {
    let dir = scratch();
    let root = dir.path();
    for id in 1..=4 { frames(&[WorkerResponse::empty(id)], root, &format!("{id}.bin")); }
    let script = r#"echo "$@" >> "$0/arguments"; while :; do
        set -- $(/bin/dd bs=1 count=4 2>/dev/null | /usr/bin/od -An -tu1)
        [ $# -eq 4 ] || exit 0
        body=$(/bin/dd bs=1 count=$(( ($1 << 24) | ($2 << 16) | ($3 << 8) | $4 )) 2>/dev/null)
        id=${body#*\"requestId\":}; id=${id%%[!0-9]*}
        echo "$body" >> "$0/requests"
        /bin/cat "$0/$id.bin"
    done"#;
    let mootai = supervisor(script, root);
    let build = |id| serde_json::from_value::<WorkerRequest>(serde_json::json!({
        "protocolVersion": 6, "requestId": id, "encode": {"model": "m", "textKind": "span", "texts": ["a"]}
    })).unwrap();
    for unit in [Some(ModelComputeUnit::Gpu), Some(ModelComputeUnit::Gpu), None, Some(ModelComputeUnit::NeuralEngine)] {
        mootai.exchange_on_unit(Some("m"), unit, None, Duration::from_secs(1), true, &build, &never()).unwrap();
    }
    assert_eq!(mootai.child_launches(), 2);
    assert_eq!(std::fs::read_to_string(root.join("arguments")).unwrap(), "--start-unit gpu\n\n");
    let requests = std::fs::read_to_string(root.join("requests")).unwrap();
    assert_eq!(requests.lines().count(), 4);
    assert!(requests.lines().all(|line| line.contains("\"model\":\"m\"")));
}

#[test]
fn idle_exit_restores_the_requested_start_unit_after_a_death() {
    let dir = scratch();
    let root = dir.path();
    frames(&[WorkerResponse::empty(2)], root, "two.bin");
    frames(&[WorkerResponse::empty(3)], root, "three.bin");
    let script = r#"echo "$@" >> "$0/arguments"; if [ ! -e "$0/started" ]; then
        /usr/bin/touch "$0/started"; next; exit 1
    fi; if [ ! -e "$0/answered" ]; then /usr/bin/touch "$0/answered"; next; /bin/cat "$0/two.bin";
    else next; /bin/cat "$0/three.bin"; fi; /bin/cat > /dev/null"#;
    let prefix: Vec<OsString> = vec!["-c".into(), format!("{NEXT}{script}").into(), root.as_os_str().to_owned()];
    let mootai = MootAIChild::new("/bin/sh", prefix, MootAIChildLimits::new(1, 0), None).unwrap();
    let build = |id| serde_json::from_value::<WorkerRequest>(serde_json::json!({
        "protocolVersion": 6, "requestId": id, "encode": {"model": "m", "textKind": "span", "texts": ["a"]}
    })).unwrap();
    let run = || mootai.exchange_on_unit(Some("m"), Some(ModelComputeUnit::Gpu), None,
        Duration::from_secs(1), true, &build, &never());
    run().unwrap();
    let lane = mootai.model_child_on("m", Some(ModelComputeUnit::Gpu)).unwrap();
    assert!(eventually(|| !lane.is_running()));
    run().unwrap();
    assert_eq!(mootai.child_launches(), 3);
    assert_eq!(std::fs::read_to_string(root.join("arguments")).unwrap(),
        "--start-unit gpu\n--start-unit cpu\n--start-unit gpu\n");
}

#[test]
fn dead_answer_fails_the_request_and_restarts_on_the_same_unit() {
    let dir = scratch();
    let root = dir.path();
    frames(&[WorkerResponse { error_code: Some("dead".into()),
        ..WorkerResponse::failure(1, "encoder broke") }], root, "dead.bin");
    frames(&[WorkerResponse::empty(2)], root, "ok.bin");
    let mootai = supervisor(r#"echo "$@" >> "$0/arguments"; if [ -e "$0/started" ]; then
        next; /bin/cat "$0/ok.bin"; else /usr/bin/touch "$0/started"; next; /bin/cat "$0/dead.bin"; fi;
        exec /bin/cat > /dev/null"#, root);
    let build = |id| serde_json::from_value::<WorkerRequest>(serde_json::json!({
        "protocolVersion": 6, "requestId": id, "encode": {"model": "m", "textKind": "span", "texts": ["a"]}
    })).unwrap();
    let run = || mootai.exchange_on_unit(Some("m"), Some(ModelComputeUnit::Gpu), None,
        Duration::from_secs(1), true, &build, &never());
    assert_eq!(run().unwrap_err(), MootAIFailure::InferenceFailed("encoder broke".into()));
    run().unwrap();
    assert_eq!(mootai.child_launches(), 2);
    assert_eq!(std::fs::read_to_string(root.join("arguments")).unwrap(), "--start-unit gpu\n--start-unit gpu\n");
}

#[test]
fn dead_answer_ignores_a_move_up_it_carries() {
    let dir = scratch();
    let root = dir.path();
    let mut dead = WorkerResponse { error_code: Some("dead".into()), ..WorkerResponse::failure(2, "encoder broke") };
    dead.load_state = Some(vec![ModelLoadStatus { model: "m".into(), state: ModelLoadState::RunningLower,
        unit: Some(ModelComputeUnit::Gpu),
        reason: Some(ModelLoadStatus::moving_up_reason(ModelComputeUnit::NeuralEngine)) }]);
    frames(&[dead], root, "dead.bin");
    frames(&[WorkerResponse::empty(3)], root, "ok.bin");
    let mootai = supervisor(r#"echo "$@" >> "$0/arguments"; if [ ! -e "$0/started" ]; then
        /usr/bin/touch "$0/started"; next; exit 1
    fi; if [ ! -e "$0/answered" ]; then /usr/bin/touch "$0/answered"; next; /bin/cat "$0/dead.bin";
    else next; /bin/cat "$0/ok.bin"; fi; /bin/cat > /dev/null"#, root);
    let build = |id| serde_json::from_value::<WorkerRequest>(serde_json::json!({
        "protocolVersion": 6, "requestId": id, "encode": {"model": "m", "textKind": "span", "texts": ["a"]}
    })).unwrap();
    let run = || mootai.exchange_on_unit(Some("m"), None, None, Duration::from_secs(1), true, &build, &never());
    assert_eq!(run().unwrap_err(), MootAIFailure::InferenceFailed("encoder broke".into()));
    assert_eq!(run().unwrap().0.request_id, 3);
    assert_eq!(mootai.child_launches(), 3);
    assert_eq!(std::fs::read_to_string(root.join("arguments")).unwrap(), "\n--start-unit gpu\n--start-unit gpu\n");
}

#[test]
fn dead_answer_resends_other_in_flight_work_on_the_same_unit() {
    let dir = scratch();
    let root = dir.path();
    frames(&[WorkerResponse { error_code: Some("dead".into()),
        ..WorkerResponse::failure(2, "encoder broke") }], root, "dead.bin");
    frames(&[WorkerResponse::empty(3)], root, "resent.bin");
    let mootai = supervisor(r#"echo "$@" >> "$0/arguments"; if [ -e "$0/started" ]; then
        next; /bin/cat "$0/resent.bin"; else /usr/bin/touch "$0/started"; next; next; /bin/cat "$0/dead.bin"; fi;
        exec /bin/cat > /dev/null"#, root);
    let run = |child: MootAIChild| std::thread::spawn(move || {
        let build = |id| serde_json::from_value::<WorkerRequest>(serde_json::json!({
            "protocolVersion": 6, "requestId": id, "encode": {"model": "m", "textKind": "span", "texts": ["a"]}
        })).unwrap();
        child.exchange_on_unit(Some("m"), Some(ModelComputeUnit::Gpu), None,
            Duration::from_secs(1), true, &build, &never())
    });
    let first = run(mootai.clone());
    assert!(eventually(|| mootai.requests_in_flight() == 1));
    let second = run(mootai.clone());
    assert_eq!(second.join().unwrap().unwrap_err(), MootAIFailure::InferenceFailed("encoder broke".into()));
    assert_eq!(first.join().unwrap().unwrap().0.request_id, 3);
    assert_eq!(mootai.child_launches(), 2);
    assert_eq!(std::fs::read_to_string(root.join("arguments")).unwrap(), "--start-unit gpu\n--start-unit gpu\n");
}

#[test]
fn encode_and_score_watchdogs_start_only_after_loading() {
    for scorer in [false, true] {
        let dir = scratch();
        let root = dir.path().to_path_buf();
        let _release_first = ReleaseOnDrop(root.join("go1"));
        let _release_second = ReleaseOnDrop(root.join("go2"));
        let mut first = WorkerResponse::empty(1);
        first.load_state = Some(vec![ModelLoadStatus { model: "m".into(), state: ModelLoadState::Running,
            unit: Some(ModelComputeUnit::Gpu), reason: None }]);
        frames(&[first], &root, "one.bin");
        frames(&[WorkerResponse::empty(2)], &root, "two.bin");
        let mootai = supervisor(r#"next; /usr/bin/touch "$0/held1"; while [ ! -e "$0/go1" ]; do /bin/sleep 0.02; done;
            /bin/cat "$0/one.bin"; next; /usr/bin/touch "$0/held2"; while [ ! -e "$0/go2" ]; do /bin/sleep 0.02; done;
            /bin/cat "$0/two.bin"; exec /bin/cat > /dev/null"#, &root);
        let run = |child: MootAIChild| std::thread::spawn(move || {
            let build = |id| {
                let operation = if scorer { serde_json::json!({"score": {"model": "m", "query": "q", "passages": ["a", "b"]}}) }
                    else { serde_json::json!({"encode": {"model": "m", "textKind": "span", "texts": ["a", "b"]}}) };
                let mut json = serde_json::json!({"protocolVersion": 6, "requestId": id});
                json.as_object_mut().unwrap().extend(operation.as_object().unwrap().clone());
                serde_json::from_value::<WorkerRequest>(json).unwrap()
            };
            child.exchange_on_unit(Some("m"), Some(ModelComputeUnit::Gpu), None, Duration::from_secs(1), true, &build, &never())
        });
        let first = run(mootai.clone());
        assert!(eventually(|| root.join("held1").exists()));
        let lane = mootai.model_child_on("m", Some(ModelComputeUnit::Gpu)).unwrap();
        assert_eq!(lane.requests_in_flight(), 1);
        assert_eq!(lane.watchdog_timeouts(), vec![None], "scorer={scorer}");
        std::fs::write(root.join("go1"), b"").unwrap();
        first.join().unwrap().unwrap();
        let second = run(mootai.clone());
        assert!(eventually(|| root.join("held2").exists()));
        assert_eq!(lane.requests_in_flight(), 1);
        assert_eq!(lane.watchdog_timeouts(), vec![Some(Duration::from_secs(70))], "scorer={scorer}");
        std::fs::write(root.join("go2"), b"").unwrap();
        second.join().unwrap().unwrap();
    }
}
