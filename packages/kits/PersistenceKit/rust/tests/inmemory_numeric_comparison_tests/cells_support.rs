//! Setup: the operators and the failure collector.

use super::*;

// ─────────────────────────────────────────────────────────────────
// Operators and the failure collector
// ─────────────────────────────────────────────────────────────────

/// A comparison leaf, or `In` over one member, on the column `x`.
#[derive(Clone, Copy, Debug)]
pub(super) enum Op {
    Eq,
    Neq,
    Lt,
    Lte,
    Gt,
    Gte,
    In,
}

pub(super) const OPS: [Op; 7] = [Op::Eq, Op::Neq, Op::Lt, Op::Lte, Op::Gt, Op::Gte, Op::In];

impl Op {
    /// The predicate `x <op> operand` on column `x` of `NUMBERS`.
    pub(super) fn predicate(self, operand: &TypedValue) -> StoragePredicate {
        let x = col(NUMBERS, "x");
        let operand = operand.clone();
        match self {
            Op::Eq => StoragePredicate::Eq(x, operand),
            Op::Neq => StoragePredicate::Neq(x, operand),
            Op::Lt => StoragePredicate::Lt(x, operand),
            Op::Lte => StoragePredicate::Lte(x, operand),
            Op::Gt => StoragePredicate::Gt(x, operand),
            Op::Gte => StoragePredicate::Gte(x, operand),
            Op::In => StoragePredicate::In(x, vec![operand]),
        }
    }

    /// Whether `x <op> operand` is TRUE when `x` orders `order` against it.
    pub(super) fn holds(self, order: Ordering) -> bool {
        match self {
            Op::Eq | Op::In => order == Ordering::Equal,
            Op::Neq => order != Ordering::Equal,
            Op::Lt => order == Ordering::Less,
            Op::Lte => order != Ordering::Greater,
            Op::Gt => order == Ordering::Greater,
            Op::Gte => order != Ordering::Less,
        }
    }
}

/// Collects every mismatch, so one run reports them all.
#[derive(Default)]
pub(super) struct Cells {
    pub(super) failures: Vec<String>,
}

impl Cells {
    /// `predicate` on `probe` matches exactly `expected`, and counts the same.
    pub(super) fn check(&mut self, probe: &dyn Probe, label: &str, predicate: StoragePredicate, expected: &[&str]) {
        let expected = sorted(expected);
        let actual = probe.matching(&predicate);
        if actual != expected {
            self.failures.push(format!(
                "{} {label}: expected {expected:?}, got {actual:?}",
                probe.name()
            ));
        }
        if let Some(counted) = probe.count(&predicate) {
            if counted != expected.len() {
                self.failures.push(format!(
                    "{} count {label}: expected {}, got {counted}",
                    probe.name(),
                    expected.len()
                ));
            }
        }
    }

    /// Fails the test, listing every mismatch, if there was any.
    pub(super) fn finish(self) {
        assert!(
            self.failures.is_empty(),
            "{} cell(s) differ:\n{}",
            self.failures.len(),
            self.failures.join("\n")
        );
    }
}

/// Records a mismatch when `actual` is not `expected`, as sorted tags.
pub(super) fn expect_tags(failures: &mut Vec<String>, label: &str, actual: Vec<String>, expected: &[&str]) {
    let expected = sorted(expected);
    if actual != expected {
        failures.push(format!("{label}: expected {expected:?}, got {actual:?}"));
    }
}

/// Records a mismatch when `actual` is not `expected`, as counts.
pub(super) fn expect_count(failures: &mut Vec<String>, label: &str, actual: usize, expected: usize) {
    if actual != expected {
        failures.push(format!("{label}: expected {expected}, got {actual}"));
    }
}
