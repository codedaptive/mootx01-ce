use genius_locus_kit::coordinator::ServeTransport;

use crate::duty_stream_support::{corpus, open, wall_now_ms};
use crate::scratch::ScratchDir;

#[test]
fn request_retrain_if_resident_reports_pending() {
    for (transport, busy, first, second) in [
        (ServeTransport::Stdio, false, false, false),
        (ServeTransport::Resident, true, false, false),
        (ServeTransport::Resident, false, true, true),
    ] {
        let scratch = ScratchDir::new("request-retrain-resident");
        let (mut coord, handle, _) = open(&scratch.file("estate.sqlite"));
        corpus(&mut coord, &handle, 8);
        coord.set_serve_transport(&handle, transport);
        let gate = coord.foreground_gate();
        let ticket = busy.then(|| gate.enter());
        let now = wall_now_ms();
        assert_eq!(coord.request_retrain_if_resident(&handle, now), first);
        assert_eq!(coord.request_retrain_if_resident(&handle, now), second);
        drop(ticket);
    }
}
