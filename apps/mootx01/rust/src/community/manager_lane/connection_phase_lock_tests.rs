// codechi:test zut
use super::ConnectionPhaseLock;
use std::cell::Cell;

type Mark = fn(&ConnectionPhaseLock);

const READ_DONE: Mark = ConnectionPhaseLock::mark_read_done;
const WRITING: Mark = ConnectionPhaseLock::begin_writing;
const WRITE_DONE: Mark = ConnectionPhaseLock::mark_write_done;

/// Each phase the serving path reaches, by the marks it makes, in order.
const PHASES: [(&str, &[Mark]); 6] = [
    ("reading", &[]),
    ("routing", &[READ_DONE]),
    ("routing, read marked twice", &[READ_DONE, READ_DONE]),
    ("writing", &[READ_DONE, WRITING]),
    ("writing, begun twice", &[READ_DONE, WRITING, WRITING]),
    ("done", &[READ_DONE, WRITING, WRITE_DONE]),
];

/// Runs `shut_down` on a lock taken through `marks` and says whether it
/// reported running, and how many times the action ran.
fn shut_down_after(marks: &[Mark], shut_down: fn(&ConnectionPhaseLock, &dyn Fn()) -> bool) -> (bool, u32) {
    let lock = ConnectionPhaseLock::default();
    marks.iter().for_each(|mark| mark(&lock));
    let calls = Cell::new(0);
    let ran = shut_down(&lock, &|| calls.set(calls.get() + 1));
    (ran, calls.get())
}

#[test]
fn shut_down_if_reading_acts_only_while_the_request_is_read() {
    let expected = [true, false, false, false, false, false];
    for ((name, marks), acts) in PHASES.into_iter().zip(expected) {
        let got = shut_down_after(marks, |lock, action| lock.shut_down_if_reading(action));
        assert_eq!(got, (acts, u32::from(acts)), "phase: {name}");
    }
}

#[test]
fn shut_down_if_writing_acts_only_while_the_answer_is_written() {
    let expected = [false, false, false, true, true, false];
    for ((name, marks), acts) in PHASES.into_iter().zip(expected) {
        let got = shut_down_after(marks, |lock, action| lock.shut_down_if_writing(action));
        assert_eq!(got, (acts, u32::from(acts)), "phase: {name}");
    }
}
