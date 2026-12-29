use std::sync::{mpsc, Arc, Mutex};

use serving_lib::{run_bridge as bridge, LineFrameSource};

use super::bridge_fakes::{reply, FnPort, RecordingLogger, RecordingSink};
use super::profile::mootx01_profile;

#[test]
fn run_bridge_waits_for_last_frame_reply() {
    let (posted_tx, posted_rx) = mpsc::sync_channel(0);
    let (release_tx, release_rx) = mpsc::sync_channel(0);
    let release_rx = Mutex::new(release_rx);
    let port = Arc::new(FnPort(move |frame: &[u8]| {
        posted_tx.send(()).unwrap();
        release_rx.lock().unwrap().recv().unwrap();
        reply(Some(200), frame)
    }));
    let release = std::thread::spawn(move || {
        if posted_rx.recv().is_ok() {
            let _ = release_tx.send(());
        }
    });
    let sink = Arc::new(RecordingSink::default());
    let logger = RecordingLogger::default();

    bridge(&mut LineFrameSource::new(b"last frame".as_slice()), port, sink.clone(), &logger, &mootx01_profile());
    let written = sink.frames();
    release.join().unwrap();
    assert_eq!(written, vec![b"last frame".to_vec()]);
}
