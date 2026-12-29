use std::cell::RefCell;
use std::rc::Rc;
use crate::ModelComputeUnit;
use super::{CompileOutcome, Waiting};

pub(crate) type Announce = Rc<dyn Fn(&str, ModelComputeUnit)>;

struct Pin {
    unit: ModelComputeUnit,
    barred: bool,
    announce: Announce,
    outcome: Option<CompileOutcome>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Captured {
    pub missing: Vec<ModelComputeUnit>,
    pub waiting: Option<Waiting>,
    pub no_rung: Option<String>,
}

thread_local! {
    static PIN: RefCell<Option<Pin>> = const { RefCell::new(None) };
    static MISSING: RefCell<Option<Captured>> = const { RefCell::new(None) };
}

struct Restore<S: 'static> {
    key: &'static std::thread::LocalKey<RefCell<Option<S>>>,
    enclosing: Option<S>,
}

impl<S: 'static> Drop for Restore<S> {
    fn drop(&mut self) {
        let enclosing = self.enclosing.take();
        let _ = self.key.try_with(|slot| *slot.borrow_mut() = enclosing);
    }
}

fn scoped<S: 'static, T>(key: &'static std::thread::LocalKey<RefCell<Option<S>>>, value: S, body: impl FnOnce() -> T)
    -> (T, Option<S>) {
    let restore = Restore { key, enclosing: key.with(|slot| slot.borrow_mut().replace(value)) };
    let value = body();
    let inner = key.with(|slot| slot.borrow_mut().take());
    drop(restore);
    (value, inner)
}

pub(crate) fn pinned<T>(unit: ModelComputeUnit, barred: bool, announce: Announce, body: impl FnOnce() -> T)
    -> (T, Option<CompileOutcome>) {
    let (value, pin) = scoped(&PIN, Pin { unit, barred, announce, outcome: None }, body);
    (value, pin.and_then(|pin| pin.outcome))
}

pub(crate) fn capturing<T>(body: impl FnOnce() -> T) -> (T, Captured) {
    let (value, captured) = scoped(&MISSING, Captured::default(), body);
    (value, captured.unwrap_or_default())
}

pub fn capturing_missing<T>(body: impl FnOnce() -> T) -> (T, Vec<ModelComputeUnit>) {
    let (value, captured) = capturing(body);
    (value, captured.missing)
}

pub fn pinned_unit() -> Option<ModelComputeUnit> {
    PIN.with(|pin| pin.borrow().as_ref().map(|pin| pin.unit))
}

pub(crate) fn pin_barred() -> bool {
    PIN.with(|pin| pin.borrow().as_ref().is_some_and(|pin| pin.barred))
}

pub fn is_capturing_missing() -> bool {
    MISSING.with(|missing| missing.borrow().is_some())
}

pub fn note_missing(unit: ModelComputeUnit) {
    MISSING.with(|missing| {
        if let Some(captured) = missing.borrow_mut().as_mut().filter(|captured| !captured.missing.contains(&unit)) {
            captured.missing.push(unit);
        }
    });
}

pub(crate) fn note_waiting(model: &str, reason: &str) {
    MISSING.with(|missing| {
        if let Some(captured) = missing.borrow_mut().as_mut() {
            captured.waiting = Some(Waiting { model: model.into(), reason: reason.into() });
        }
    });
}

pub(crate) fn note_no_rung(reasons: &str) {
    MISSING.with(|missing| {
        if let Some(captured) = missing.borrow_mut().as_mut() {
            captured.no_rung = Some(reasons.into());
        }
    });
}

pub(crate) fn announce(model: &str, unit: ModelComputeUnit) {
    if let Some(announce) = PIN.with(|pin| pin.borrow().as_ref().map(|pin| Rc::clone(&pin.announce))) {
        announce(model, unit);
    }
}

pub(crate) fn record_outcome(outcome: CompileOutcome) {
    PIN.with(|pin| {
        if let Some(pin) = pin.borrow_mut().as_mut() {
            pin.outcome = Some(outcome);
        }
    });
}
