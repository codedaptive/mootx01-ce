// codechi:test zit
//! The admission controller's busy refusals: ordinary operations are refused busy
//! while a boundary is open, a boundary is refused busy while an ordinary operation
//! runs, and ordinary calls inside the body are refused.

use super::*;

/// While a boundary is open, every ordinary entry from another thread is refused with
/// StoreUnavailable before any work; peak still answers. After the boundary they run.
#[test]
fn ordinary_operation_busy_during_boundary() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.publish_base(MODEL, "base", 0, 2);
        let mut seen = Vec::new();
        let mut peak = None;
        let outcome = boundary(&rig.store, |_| {
            let (calls, value) = std::thread::scope(|scope| {
                scope
                    .spawn(|| (ordinary_calls(&rig), rig.store.peak_shadow_storage_bytes(MODEL)))
                    .join()
                    .expect("ordinary thread")
            });
            seen = calls;
            peak = Some(value);
            Ok(())
        });
        for (name, result) in &seen {
            assert_busy(result, &rig.case(name));
        }
        assert_eq!(peak, Some(0), "{}", rig.case("peak answers during a boundary"));
        assert_eq!(outcome, Ok(()), "{}", rig.case("ordinary refusals do not poison the session"));
        assert_eq!(rig.items_at(MODEL, 0), vec!["base-0", "base-1"], "{}", rig.case("refused writes wrote nothing"));
        assert_eq!(rig.registry(OTHER_MODEL), None, "{}", rig.case("refused begin wrote nothing"));
        assert_eq!(rig.store.serving_generation(MODEL), Ok(0), "{}", rig.case("ordinary entry after"));
    }
}

/// A boundary entered while an ordinary operation holds its permit is refused busy before
/// PK, with the body not invoked; the ordinary operation completes, and a later boundary runs.
#[test]
fn boundary_busy_while_ordinary_in_flight() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let (entered_tx, entered_rx) = channel::<()>();
        let (release_tx, release_rx) = channel::<()>();
        rig.tap.arm(READS, "vector_generations", Moment::Before, Box::new(move || {
            entered_tx.send(()).expect("signal entry");
            release_rx.recv().expect("await release");
            Ok(())
        }));
        std::thread::scope(|scope| {
            let ordinary = scope.spawn(|| rig.store.building_shadow_generations());
            entered_rx.recv().expect("the ordinary operation reached its read");
            let invoked = AtomicBool::new(false);
            let busy = boundary(&rig.store, |_| {
                invoked.store(true, Ordering::SeqCst);
                Ok(())
            });
            assert!(matches!(busy, Err(SynapseKitError::StoreUnavailable(_))), "{}: {busy:?}", rig.case("busy"));
            assert!(!invoked.load(Ordering::SeqCst), "{}", rig.case("the body is not invoked"));
            release_tx.send(()).expect("release");
            assert!(ordinary.join().expect("ordinary thread").is_ok(), "{}", rig.case("ordinary completes"));
        });
        boundary(&rig.store, |rows| rig.store.begin_shadow_generation_into(&[MODEL], rows))
            .expect("a boundary after the ordinary operation runs");
        assert_eq!(rig.registry(MODEL).and_then(|reg| reg.shadow), Some(1), "{}", rig.case("registry"));
    }
}

/// An ordinary call made on the body thread, inside the body, is refused with
/// StoreUnavailable before any I/O, and writes nothing.
#[test]
fn nested_ordinary_call_in_body_is_refused() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let mut seen = Vec::new();
        let mut io = (0, 0);
        let _ = boundary(&rig.store, |_| {
            io.0 = rig.tap.io_on(me());
            seen = ordinary_calls(&rig);
            io.1 = rig.tap.io_on(me());
            Ok(())
        });
        for (name, result) in &seen {
            assert_busy(result, &rig.case(&format!("nested {name}")));
        }
        assert_eq!(io.0, io.1, "{}", rig.case("nested ordinary calls reach no row"));
        assert_eq!(rig.rows("vectors"), Vec::<Row>::new(), "{}", rig.case("vectors"));
        assert_eq!(rig.registry(OTHER_MODEL), None, "{}", rig.case("registry"));
        assert_eq!(rig.claims.claimants(&claim_key()), Ok(Vec::new()), "{}", rig.case("claims"));
    }
}
