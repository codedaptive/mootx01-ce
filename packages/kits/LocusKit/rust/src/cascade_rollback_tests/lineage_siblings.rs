// codechi:test zit
use super::*;
use super::test_support::*;

#[test]
fn named_capture_supersedes_lineage_siblings() {
    run_backends(|sqlite| {
        for sibling_state in [State::Active, State::Contested] {
            let f = fixture(sqlite, false);
            let (prior, sibling) = lineage_pair(&f, State::Accepted, sibling_state);
            let expected_reason = "supersession cascade, lineageID 0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D";
            let successor = f.estate.capture(named(&prior.id, None), NOW + 2_000).unwrap();
            for old in [&prior, &sibling] {
                assert_eq!(f.estate.get_drawer(&old.id).unwrap().unwrap().state(), State::Superseded);
                let events = f.estate.store.audit_events_for_row(&old.id).unwrap();
                let flips: Vec<_> = events.iter().filter(|e| e.verb == "supersede").collect();
                assert_eq!(flips.len(), 1);
                assert_eq!(flips[0].reason.as_deref(), Some(expected_reason));
                assert_eq!(flips[0].actor, successor.added_by);
                assert_eq!(flips[0].hlc.physical_time, successor.filed_at);
            }
            let prior_flip = f.estate.store.audit_events_for_row(&prior.id).unwrap().into_iter()
                .find(|e| e.verb == "supersede").unwrap();
            let sibling_flip = f.estate.store.audit_events_for_row(&sibling.id).unwrap().into_iter()
                .find(|e| e.verb == "supersede").unwrap();
            assert!(prior_flip.hlc < sibling_flip.hlc, "the named prior must flip before its siblings");
            assert_supersedes(&f, &[successor.id.clone()], &[(&prior.id, None), (&sibling.id, None)]);
            let live: Vec<_> = f.estate.all_drawers().unwrap().into_iter()
                .filter(|d| d.lineage_id == prior.lineage_id && matches!(d.state(), State::Active | State::Contested))
                .map(|d| d.id).collect();
            assert_eq!(live, vec![successor.id]);
        }
    });
}

#[test]
fn named_capture_pending_sibling_refuses() {
    run_backends(|sqlite| {
        for batch in [false, true] {
            let f = fixture(sqlite, false);
            let (prior, older_pending) = lineage_pair(&f, State::Accepted, State::Accepted);
            let pending = f.estate.capture(frame("newest pending sibling", Some(prior.lineage_id)), NOW + 1_500).unwrap();
            set_state(&f, &older_pending, State::Pending);
            set_state(&f, &pending, State::Pending);
            let before = snapshot(&f);
            let request = named(&prior.id, None);
            let result = if batch {
                f.estate.capture_batch(vec![frame("earlier unrelated batch write", None), request], NOW + 2_000).map(|_| ())
            } else {
                f.estate.capture(request, NOW + 2_000).map(|_| ())
            };
            assert_eq!(result, Err(LocusKitError::DisciplineViolation {
                from: State::Pending.raw_value(), to: State::Superseded.raw_value(),
                reason: format!("cannot supersede a pending memory; confirm or reject it first (pending memory {})", pending.id),
            }));
            assert_eq!(snapshot(&f), before, "single and batch pending refusal must retain no writes");
        }
    });
}

#[test]
fn named_capture_accepted_sibling_stays() {
    run_backends(|sqlite| {
        let f = fixture(sqlite, false);
        let (prior, sibling) = lineage_pair(&f, State::Accepted, State::Accepted);
        let before = f.estate.get_drawer(&sibling.id).unwrap().unwrap();
        let audit_before = format!("{:?}", f.estate.store.audit_events_for_row(&sibling.id).unwrap());
        let successor = f.estate.capture(named(&prior.id, None), NOW + 2_000).unwrap();
        assert_eq!(f.estate.get_drawer(&prior.id).unwrap().unwrap().state(), State::Superseded);
        assert_eq!(f.estate.get_drawer(&sibling.id).unwrap().unwrap(), before);
        assert_eq!(format!("{:?}", f.estate.store.audit_events_for_row(&sibling.id).unwrap()), audit_before);
        assert_supersedes(&f, &[successor.id], &[(&prior.id, None)]);
    });
}

#[test]
fn named_capture_writes_one_supersedes_tunnel_per_flip() {
    run_backends(|sqlite| {
        let f = fixture(sqlite, false);
        let (prior, sibling) = lineage_pair(&f, State::Active, State::Contested);
        let successor = f.estate.capture(named(&prior.id, None), NOW + 2_000).unwrap();
        assert_supersedes(&f, &[successor.id], &[(&prior.id, None), (&sibling.id, None)]);
    });
}

#[test]
fn capture_batch_writes_one_supersedes_tunnel_per_flip() {
    run_backends(|sqlite| {
        let f = fixture(sqlite, false);
        let (prior, sibling) = lineage_pair(&f, State::Active, State::Contested);
        let written = f.estate.capture_batch(vec![frame("unrelated batch capture", None), named(&prior.id, None)], NOW + 2_000).unwrap();
        let sources: Vec<_> = written.iter().map(|d| d.id.clone()).collect();
        assert_supersedes(&f, &sources, &[(&prior.id, Some(&sources[1])), (&sibling.id, Some(&sources[1]))]);
        // A named capture also sees an active sibling created earlier in its own batch.
        let f = fixture(sqlite, false);
        let prior = f.estate.capture(frame("accepted batch prior", None), NOW).unwrap();
        set_state(&f, &prior, State::Accepted);
        let written = f.estate.capture_batch(vec![frame("earlier sibling", Some(prior.lineage_id)),
            frame("unrelated batch capture", None), named(&prior.id, None)], NOW + 2_000).unwrap();
        let sources: Vec<_> = written.iter().map(|d| d.id.clone()).collect();
        assert_supersedes(&f, &sources, &[(&prior.id, Some(&sources[2])), (&sources[0], Some(&sources[2]))]);
        assert_eq!(f.estate.get_drawer(&sources[0]).unwrap().unwrap().state(), State::Superseded);
    });
}

#[test]
fn named_capture_lineage_mismatch_text() {
    run_backends(|sqlite| {
        let f = fixture(sqlite, false);
        let prior = f.estate.capture(frame("mismatch prior", None), NOW).unwrap();
        let before = snapshot(&f);
        let error = f.estate.capture(named(&prior.id, Some(Uuid::new_v4())), NOW + 1_000).unwrap_err();
        assert_eq!(error, LocusKitError::InvalidContent(
            "capture lineage must match the named predecessor's lineage".into()));
        assert_eq!(snapshot(&f), before);
    });
}
