//! The bounded-call fakes (latch, stalled op, call counter, fake timer) the
//! integration program's gate and fall-back watch tests share. The fake timer
//! comes from `OnnxCallBounds::with_fake_timer`, built with `test-seams`.
//! A module that uses only part of the surface would warn on the rest.
#![allow(dead_code)]

use std::sync::{Arc, Condvar, Mutex};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use corpus_kit::encoder::EncoderError;
use corpus_kit_providers::OnnxCallBounds;

#[derive(Default)]
pub(crate) struct Latch(Mutex<bool>, Condvar);

impl Latch {
    pub(crate) fn open(&self) {
        *self.0.lock().unwrap() = true;
        self.1.notify_all();
    }

    pub(crate) fn wait(&self) {
        let mut open = self.0.lock().unwrap();
        while !*open { open = self.1.wait(open).unwrap(); }
    }
}

#[derive(Default)]
pub(crate) struct Stall {
    pub(crate) started: Latch,
    pub(crate) release: Latch,
    pub(crate) finished: Latch,
}

impl Stall {
    pub(crate) fn wait(&self) {
        self.started.open();
        self.release.wait();
        self.finished.open();
    }

    pub(crate) fn end(&self) {
        self.release.open();
        self.finished.wait();
    }
}

#[derive(Default)]
pub(crate) struct CallCount(AtomicUsize);
impl CallCount {
    pub(crate) fn add(&self) { self.0.fetch_add(1, Ordering::SeqCst); }
    pub(crate) fn value(&self) -> usize { self.0.load(Ordering::SeqCst) }
}

#[derive(Default)]
pub(crate) struct Timer {
    pub(crate) durations: Mutex<Vec<Duration>>,
    pub(crate) started: Latch,
    pub(crate) fire: Latch,
    pub(crate) finished: Latch,
}

impl Timer {
    pub(crate) fn bounds(self: &Arc<Self>) -> OnnxCallBounds {
        let timer = Arc::clone(self);
        OnnxCallBounds::with_fake_timer(
            Duration::from_secs(30),
            Arc::new(move |duration| {
                timer.durations.lock().unwrap().push(duration);
                timer.started.open();
                timer.fire.wait();
                timer.finished.open();
            }),
        )
    }

    pub(crate) fn values(&self) -> Vec<Duration> { self.durations.lock().unwrap().clone() }
    pub(crate) fn end(&self) { self.started.wait(); self.fire.open(); self.finished.wait(); }
}

pub(crate) struct CreateRow {
    pub(crate) name: &'static str,
    pub(crate) dead_first: bool,
    pub(crate) answer: Result<i32, EncoderError>,
    pub(crate) expected: Result<i32, EncoderError>,
    pub(crate) op_calls: usize,
    pub(crate) dead_after: Option<&'static str>,
    pub(crate) armed: Vec<Duration>,
}
