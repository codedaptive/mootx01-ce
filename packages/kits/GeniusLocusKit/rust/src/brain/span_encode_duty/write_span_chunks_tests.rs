// codechi:test zut

use std::sync::Mutex;

use synapsekit::vector_store::{SpanVectorInput, SpanVectorWrite};

use super::encode_batch_with;
use super::span_encode_test_support::{FakeContext, FakeEncoder};
use super::SpanVectorWriter;
use crate::{ForegroundGate, ForegroundTicket};

#[derive(Clone, Copy)]
enum Act {
    EnterGate,
    Erase(&'static str),
    Fail,
}

struct ChunkWriter<'a> {
    context: &'a FakeContext,
    gate: ForegroundGate,
    act: Option<(usize, Act)>,
    ticket: Mutex<Option<ForegroundTicket>>,
    batches: Mutex<Vec<Vec<String>>>,
    rows: Mutex<Vec<String>>,
    events: Mutex<Vec<&'static str>>,
}

impl SpanVectorWriter for ChunkWriter<'_> {
    fn write_span_vectors(&self, _: &str, _: &str, _: &str, _: &[SpanVectorInput]) -> Result<(), String> {
        Err("unused".into())
    }
    fn begin_batch(&self) -> Result<(), String> {
        self.events.lock().unwrap().push("begin");
        Ok(())
    }
    fn end_batch(&self) -> Result<(), String> {
        self.events.lock().unwrap().push("end");
        Ok(())
    }
    fn write_span_vectors_batch(&self, writes: &[SpanVectorWrite]) -> Result<(), String> {
        self.events.lock().unwrap().push("write");
        let mut batches = self.batches.lock().unwrap();
        batches.push(writes.iter().map(|write| write.item_id.clone()).collect());
        match self.act {
            Some((call, Act::EnterGate)) if call == batches.len() => *self.ticket.lock().unwrap() = Some(self.gate.enter()),
            Some((call, Act::Erase(id))) if call == batches.len() => self.context.erase_after_snapshot(id),
            Some((call, Act::Fail)) if call == batches.len() => return Err("disk full".into()),
            _ => {}
        }
        self.rows.lock().unwrap().extend(writes.iter().map(|write| write.item_id.clone()));
        Ok(())
    }
}

#[test]
fn encode_batch_with_writes_in_chunks_and_gives_way_between_them() {
    let all: Vec<usize> = (0..20).collect();
    let rows: [(&str, Option<(usize, Act)>, &[usize], (usize, usize, usize, bool), Vec<usize>); 5] = [
        ("no gate", None, &[8, 8, 4], (20, 0, 0, false), all.clone()),
        ("gate entered during chunk 1", Some((1, Act::EnterGate)), &[8], (8, 0, 0, true), (0..8).collect()),
        ("gate entered during chunk 2", Some((2, Act::EnterGate)), &[8, 8], (16, 0, 0, true), (0..16).collect()),
        ("d-10 erased during chunk 1", Some((1, Act::Erase("d-10"))), &[8, 7, 4], (19, 1, 0, false),
            all.iter().copied().filter(|&i| i != 10).collect()),
        ("chunk 2 batch write fails", Some((2, Act::Fail)), &[8, 8, 1, 1, 1, 1, 1, 1, 1, 1, 4], (20, 0, 0, false), all.clone()),
    ];
    for (name, act, sizes, expected, indexed) in rows {
        let drawers: Vec<(String, String)> = (0..20).map(|i| (format!("d-{i}"), format!("short note {i}"))).collect();
        let context = FakeContext::new(drawers);
        let gate = ForegroundGate::default();
        let writer = ChunkWriter {
            context: &context, gate: gate.clone(), act, ticket: Mutex::new(None),
            batches: Mutex::new(vec![]), rows: Mutex::new(vec![]), events: Mutex::new(vec![]),
        };

        let result = encode_batch_with(&context, Some(&FakeEncoder::new()), &writer, 64, Some(&gate)).unwrap();

        let ids: Vec<String> = indexed.iter().map(|i| format!("d-{i}")).collect();
        let batch_sizes: Vec<usize> = writer.batches.lock().unwrap().iter().map(Vec::len).collect();
        assert_eq!(batch_sizes, sizes, "{name}");
        assert_eq!((result.encoded, result.skipped, result.failed, result.gave_way), expected, "{name}");
        assert_eq!(context.indexed_ids(), ids, "{name}");
        assert_eq!(*writer.rows.lock().unwrap(), ids, "{name}");
        let events = writer.events.lock().unwrap();
        assert_eq!((events.first(), events.last()), (Some(&"begin"), Some(&"end")), "{name}");
        assert_eq!(events.iter().filter(|&&event| event != "write").count(), 2, "{name}");
    }
}
