// codechi:test rit
use serving_lib::FrameSink;

use super::support::{capture_logger, FailingWriter, SharedBuf};
use crate::commands::proxy::writer_frame_sink::WriterFrameSink;

#[test]
fn writer_frame_sink_ends_each_frame_with_lf_and_logs_a_failed_write() {
    let (log, logger) = capture_logger();
    let out = SharedBuf::default();
    let sink = WriterFrameSink::new(out.clone(), logger.clone());
    sink.write_frame(br#"{"id":1}"#);
    sink.write_frame(br#"{"id":2}"#);
    assert_eq!(out.text(), "{\"id\":1}\n{\"id\":2}\n");
    assert_eq!(log.text(), "");

    WriterFrameSink::new(FailingWriter, logger).write_frame(br#"{"id":3}"#);
    assert_eq!(log.text(), "mootx01 proxy: stdout write failed (client hung up)\n");
}
