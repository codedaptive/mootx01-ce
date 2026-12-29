use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use locus_kit::frames::TunnelCaptureFrame;

use crate::governor_graph_analytics_support::{
    capture_drawer, make_governor, recording_handler, T0_SECS,
};

#[test]
fn graph_analytics_runs_again_after_tunnel_retire_only() {
    let _guard = crate::serial::shared();
    let (mut gov, coord, handle) = make_governor();
    gov.set_graph_analytics_cadence_ms(600_000);
    let recorded: Arc<Mutex<Vec<SystemTime>>> = Arc::new(Mutex::new(Vec::new()));
    gov.set_graph_analytics_handler(recording_handler(Arc::clone(&recorded)));

    let now_ms = T0_SECS as i64 * 1_000;
    let mut frame =
        TunnelCaptureFrame::new("wing", "test-room", "wing", "test-room", "related", "user");
    frame.source_drawer_id = Some(capture_drawer(&coord, &handle, "tunnel source", now_ms));
    frame.target_drawer_id = Some(capture_drawer(&coord, &handle, "tunnel target", now_ms));
    let tunnel =
        coord.lock().unwrap().capture_tunnel(&handle, frame, now_ms).expect("capture tunnel");

    let t0 = UNIX_EPOCH + Duration::from_secs(T0_SECS);
    assert!(gov.tick(t0).graph_analytics_fired);
    assert_eq!(*recorded.lock().unwrap(), [t0]);

    assert!(gov.tick(t0 + Duration::from_secs(600)).graph_analytics_fired);
    assert_eq!(*recorded.lock().unwrap(), [t0], "an unchanged estate must not call the handler");

    {
        let coord = coord.lock().unwrap();
        let read = || {
            let signature = coord.topology_change_signature(&handle).expect("signature");
            (signature, coord.all_tunnels(&handle).expect("tunnels").len())
        };
        let (signature_before, tunnels_before) = read();
        coord.retire_tunnel(&handle, &tunnel.id, "user", T0_SECS as i64 + 601).expect("retire");
        let (signature_after, tunnels_after) = read();

        let counts_gate = |signature: &str| -> Vec<String> {
            signature.split(',').take(2).map(str::to_owned).collect()
        };
        assert_ne!(signature_before, signature_after, "retiring must move the signature");
        assert_eq!(
            counts_gate(&signature_before),
            counts_gate(&signature_after),
            "retiring must leave the audit and tunnel row counts alone"
        );
        assert_eq!((tunnels_before, tunnels_after), (1, 1));
    }

    let t_after_retire = t0 + Duration::from_secs(1_200);
    assert!(gov.tick(t_after_retire).graph_analytics_fired);
    assert_eq!(
        *recorded.lock().unwrap(),
        [t0, t_after_retire],
        "a tunnel retire alone must call the handler again"
    );
}
