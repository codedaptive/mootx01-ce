// codechi:test zit
mod refused_descriptor_support;

use std::collections::BTreeMap;
use std::io::Cursor;

use model_runtime_kit::classifier_worker::serve_classifier;
use model_runtime_kit::mootai_wire::answer;
use model_runtime_kit::protocol::{read_frame, write_frame, ClassifierOutput, ClassifierScore, ClassifierUnload,
    WorkerRequest, WorkerResponse};
use model_runtime_kit::{ModelHost, ModelHostError, ModelHostLoaders, ModelLoadState, ModelPackageDescriptor,
    ModelPlacements, ModelRuntimeBackend, RuntimeFailure};
use refused_descriptor_support::{classify, counting_host, descriptor, descriptor_in, join_a_held_load, load, refused_as,
    scoring_host, Scoring};

#[test]
fn a_refused_descriptor_load_is_unsupported_and_the_child_keeps_serving() {
    let host = scoring_host();
    let served = descriptor(&["K"]);
    let loaded = answer(&load(1, &served), &host);
    assert_eq!(loaded.acknowledged_package_id.as_deref(), Some(served.package_id.as_str()));

    let refused = answer(&load(2, &descriptor(&["\u{212A}", "K"])), &host);
    assert_eq!(refused.request_id, 2);
    assert_eq!(refused.runtime_failure.as_deref(), Some("unsupportedPackage"));
    assert_eq!(refused.error.as_deref(), Some("unsupportedPackage"));
    assert_eq!(refused.error_code, None);

    let classified = answer(&classify(3, &served.package_id), &host);
    assert_eq!(classified.request_id, 3);
    assert_eq!(classified.error, None);
    assert_eq!(classified.classification, Some(ClassifierOutput { covered_labels: 1, truncated: false,
        scores: vec![ClassifierScore { label_id: "l".into(), value: 0.5 }] }));
}

#[test]
fn a_refused_descriptor_never_reaches_the_loader() {
    let rows = [("task kind", descriptor(&["\u{212A}", "K"])), ("language", descriptor_in(&["K"], &["\u{00E9}"]))];
    for (name, refused) in rows {
        let (host, loads) = counting_host();
        let served = descriptor(&["K"]);
        let loaded = answer(&load(1, &served), &host);
        assert_eq!(loaded.acknowledged_package_id.as_deref(), Some(served.package_id.as_str()), "{name}");

        let answered = answer(&load(2, &refused), &host);
        assert_eq!(answered.request_id, 2, "{name}");
        assert_eq!(answered.runtime_failure.as_deref(), Some("unsupportedPackage"), "{name}");
        assert_eq!(answered.error.as_deref(), Some("unsupportedPackage"), "{name}");
        assert_eq!(answered.error_code, None, "{name}");
        assert_eq!(*loads.lock().unwrap(), BTreeMap::from([(served.package_id, 1)]), "{name}");
    }
}

#[test]
fn a_refused_descriptor_with_no_loader_is_unsupported() {
    type Prepare = fn(&ModelHost, &ModelPackageDescriptor);
    let rows: [(&str, Prepare, ModelLoadState); 2] = [
        ("already off", |host, refused| { answer(&load(1, refused), host); }, ModelLoadState::Off),
        ("waiting", |host, refused| host.record_failure(&refused.package_id, &ModelHostError::Unavailable {
            model: refused.package_id.clone(), state: ModelLoadState::Waiting, reason: None }), ModelLoadState::Waiting),
    ];
    for (name, prepare, state) in rows {
        let host = ModelHost::new(ModelHostLoaders::default());
        let refused = descriptor(&["\u{212A}", "K"]);
        prepare(&host, &refused);
        let before = host.load_states();
        assert_eq!(before.iter().map(|s| (s.model.as_str(), s.state)).collect::<Vec<_>>(),
            [(refused.package_id.as_str(), state)], "{name}");

        let answered = answer(&load(2, &refused), &host);
        assert_eq!(answered.request_id, 2, "{name}");
        assert_eq!(answered.runtime_failure.as_deref(), Some("unsupportedPackage"), "{name}");
        assert_eq!(answered.error.as_deref(), Some("unsupportedPackage"), "{name}");
        assert_eq!(answered.error_code, None, "{name}");
        assert_eq!(host.load_states(), before, "{name}");
    }
}

#[test]
fn a_refused_descriptor_at_another_version_is_answered_by_version() {
    let host = scoring_host();
    let served = descriptor(&["K"]);
    let loaded = answer(&load(1, &served), &host);
    assert_eq!(loaded.acknowledged_package_id.as_deref(), Some(served.package_id.as_str()));

    let refused = descriptor(&["\u{212A}", "K"]);
    let alone = WorkerRequest { protocol_version: 5, ..load(4, &refused) };
    let beside_an_unload = WorkerRequest { request_id: 6,
        classifier_unload: Some(ClassifierUnload { package_id: refused.package_id.clone() }), ..alone.clone() };
    for request in [alone, beside_an_unload] {
        let id = request.request_id;
        let answered = answer(&request, &host);
        assert_eq!(answered.request_id, id);
        assert_eq!(answered.error.as_deref(), Some("unsupported mootai protocol 5"), "request {id}");
        assert_eq!(answered.runtime_failure, None, "request {id}");
        assert_eq!(answered.error_code, None, "request {id}");
    }
    assert!(host.load_states().iter().all(|s| s.model != refused.package_id));

    let classified = answer(&classify(5, &served.package_id), &host);
    assert_eq!(classified.request_id, 5);
    assert_eq!(classified.error, None);
    assert_eq!(classified.classification, Some(ClassifierOutput { covered_labels: 1, truncated: false,
        scores: vec![ClassifierScore { label_id: "l".into(), value: 0.5 }] }));
}

#[test]
fn a_refused_descriptor_does_not_join_a_load_in_flight() {
    let valid = descriptor(&["K"]);
    let (led, refused, host) = join_a_held_load(&valid);
    assert_eq!(led.request_id, 1);
    assert_eq!(led.acknowledged_package_id.as_deref(), Some(valid.package_id.as_str()));
    assert_eq!(led.error, None);
    assert_eq!(refused.request_id, 2);
    assert_eq!(refused.acknowledged_package_id, None);
    assert_eq!(refused.runtime_failure.as_deref(), Some("unsupportedPackage"));
    assert_eq!(refused.error.as_deref(), Some("unsupportedPackage"));
    assert_eq!(refused.error_code, None);
    let states = host.load_states();
    assert_eq!(states.iter().map(|s| s.model.as_str()).collect::<Vec<_>>(), [valid.package_id.as_str()]);
    assert_eq!(states[0].state, ModelLoadState::Running);
}

#[test]
fn a_refused_descriptor_beside_another_operation_is_answered_by_operation_count() {
    let refused = descriptor(&["\u{212A}", "K"]);
    let both = WorkerRequest { classifier_unload: Some(ClassifierUnload { package_id: refused.package_id.clone() }),
        ..load(1, &refused) };
    let answered = answer(&both, &scoring_host());
    assert_eq!(answered.request_id, 1);
    assert_eq!(answered.error.as_deref(), Some("mootai request must select exactly one operation"));
    assert_eq!(answered.runtime_failure, None);
    assert_eq!(answered.error_code, None);
}

#[test]
fn a_refused_descriptor_for_a_loaded_package_leaves_it_serving() {
    let host = scoring_host();
    let served = descriptor(&["K"]);
    let loaded = answer(&load(1, &served), &host);
    assert_eq!(loaded.acknowledged_package_id.as_deref(), Some(served.package_id.as_str()));
    let before = host.load_states();

    let answered = answer(&load(2, &refused_as(&served.package_id)), &host);
    assert_eq!(answered.request_id, 2);
    assert_eq!(answered.acknowledged_package_id, None);
    assert_eq!(answered.runtime_failure.as_deref(), Some("unsupportedPackage"));
    assert_eq!(answered.error.as_deref(), Some("unsupportedPackage"));
    assert_eq!(answered.error_code, None);
    let states = host.load_states();
    assert_eq!(states, before);
    assert_eq!(states.iter().map(|s| s.model.as_str()).collect::<Vec<_>>(), [served.package_id.as_str()]);
    assert_eq!(states[0].state, ModelLoadState::Running);
    let classified = answer(&classify(3, &served.package_id), &host);
    assert_eq!(classified.error, None);
    assert_eq!(classified.classification, Some(ClassifierOutput { covered_labels: 1, truncated: false,
        scores: vec![ClassifierScore { label_id: "l".into(), value: 0.5 }] }));
}

#[test]
fn a_refused_descriptor_with_a_loader_preserves_waiting_or_off() {
    let refused = descriptor(&["\u{212A}", "K"]);
    let rows = [
        ("waiting", ModelHostError::Unavailable { model: refused.package_id.clone(), state: ModelLoadState::Waiting,
            reason: None }),
        ("off", ModelHostError::Failed("unsupportedPackage".into())),
    ];
    for (name, recorded) in rows {
        let host = scoring_host();
        host.record_failure(&refused.package_id, &recorded);
        let before = host.load_states();
        let answered = answer(&load(1, &refused), &host);
        assert_eq!(answered.request_id, 1, "{name}");
        assert_eq!(answered.runtime_failure.as_deref(), Some("unsupportedPackage"), "{name}");
        assert_eq!(answered.error.as_deref(), Some("unsupportedPackage"), "{name}");
        assert_eq!(answered.error_code, None, "{name}");
        assert_eq!(host.load_states(), before, "{name}");
    }
}

#[test]
fn a_refused_descriptor_load_is_answered_and_the_worker_keeps_serving() {
    let mut loaded_ids = Vec::new();
    let mut loader = |descriptor: &ModelPackageDescriptor, _: Option<&str>| -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        loaded_ids.push(descriptor.package_id.clone());
        Ok(Box::new(Scoring))
    };
    let served_id = descriptor(&["K"]).package_id;
    let refused = descriptor(&["\u{212A}", "K"]);
    let mut input = Vec::new();
    let other_version = WorkerRequest { protocol_version: 5, ..load(4, &refused) };
    let two_operations = WorkerRequest { classifier_unload: Some(ClassifierUnload { package_id: served_id.clone() }),
        ..load(5, &refused) };
    for request in [&load(1, &descriptor(&["K"])), &load(2, &refused), &load(7, &descriptor_in(&["K"], &["\u{00E9}"])),
        &other_version, &two_operations, &load(6, &refused_as(&served_id)), &classify(3, &served_id)] {
        write_frame(&mut input, request).unwrap();
    }
    let mut output = Vec::new();
    assert_eq!(serve_classifier(&mut Cursor::new(input), &mut output, &mut loader, &ModelPlacements::default()), Ok(()));

    let mut answers = Cursor::new(output);
    let loaded: WorkerResponse = read_frame(&mut answers).unwrap();
    assert_eq!((loaded.request_id, loaded.acknowledged_package_id.as_deref()), (1, Some(served_id.as_str())));
    for (name, id) in [("task kind", 2), ("language", 7)] {
        let refused: WorkerResponse = read_frame(&mut answers).unwrap();
        assert_eq!(refused.request_id, id, "{name}");
        assert_eq!(refused.runtime_failure.as_deref(), Some("unsupportedPackage"), "{name}");
        assert_eq!(refused.error.as_deref(), Some("unsupportedPackage"), "{name}");
        assert_eq!(refused.error_code, None, "{name}");
    }
    let by_version: WorkerResponse = read_frame(&mut answers).unwrap();
    assert_eq!(by_version.request_id, 4);
    assert_eq!(by_version.error.as_deref(), Some("unsupported classifier worker protocol 5"));
    assert_eq!(by_version.runtime_failure, None);
    assert_eq!(by_version.error_code, None);
    let by_count: WorkerResponse = read_frame(&mut answers).unwrap();
    assert_eq!(by_count.request_id, 5);
    assert_eq!(by_count.error.as_deref(), Some("classifier worker request must select exactly one operation"));
    assert_eq!(by_count.runtime_failure, None);
    let refused: WorkerResponse = read_frame(&mut answers).unwrap();
    assert_eq!(refused.request_id, 6);
    assert_eq!(refused.acknowledged_package_id, None);
    assert_eq!(refused.runtime_failure.as_deref(), Some("unsupportedPackage"));
    assert_eq!(refused.error.as_deref(), Some("unsupportedPackage"));
    assert_eq!(refused.error_code, None);
    let classified: WorkerResponse = read_frame(&mut answers).unwrap();
    assert_eq!((classified.request_id, classified.error.as_deref()), (3, None));
    assert_eq!(classified.classification, Some(ClassifierOutput { covered_labels: 1, truncated: false,
        scores: vec![ClassifierScore { label_id: "l".into(), value: 0.5 }] }));
    assert_eq!(loaded_ids, [served_id]);
}

#[test]
fn a_malformed_sibling_beside_a_refused_descriptor_faults_and_a_well_formed_one_is_answered() {
    let alone = load(1, &descriptor(&["\u{212A}", "K"]));
    let both = WorkerRequest { classify: classify(1, "p").classify, ..alone.clone() };
    let rows = [
        (&both, "/classify/limit", serde_json::json!(1), true),
        (&both, "/classify/limit", serde_json::json!("x"), false),
    ];
    for (request, field, value, served) in rows {
        let mut frame = serde_json::to_value(request).unwrap();
        *frame.pointer_mut(field).unwrap() = value.clone();
        let mut input = Vec::new();
        write_frame(&mut input, &frame).unwrap();
        let mut output = Vec::new();
        let mut loader = |_: &ModelPackageDescriptor, _: Option<&str>| -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
            Err(RuntimeFailure::UnsupportedPackage)
        };
        let outcome = serve_classifier(&mut Cursor::new(input), &mut output, &mut loader, &ModelPlacements::default());
        assert_eq!(outcome.is_ok(), served, "{field} {value}");
        assert_eq!(output.is_empty(), !served, "{field} {value}");
    }
}
