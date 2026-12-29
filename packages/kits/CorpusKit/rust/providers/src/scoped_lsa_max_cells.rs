//! The wing LSA full-vocabulary matrix budget in force, and its test seam.
//!
//! A wing build refuses with `full_vocabulary_matrix_budget` when its
//! document-by-term matrix has more cells than the budget. Production always
//! uses `SCOPED_LSA_MAX_CELLS`. With the `test-seams` feature a test may lower
//! the budget for the calling thread only, so a small cohort exercises the
//! refusal; the Swift twin is `ScopedLSAIndex.maxCellsForTests` (a task-local).
#[cfg(feature = "test-seams")]
use std::cell::Cell;

/// True when a `documents` by `vocabulary` matrix fits `budget` cells; a cell
/// count that overflows `usize` never fits.
pub(crate) fn matrix_fits(documents: usize, vocabulary: usize, budget: usize) -> bool {
    documents.checked_mul(vocabulary).is_some_and(|cells| cells <= budget)
}

/// The cell budget a wing build on this thread must meet.
#[cfg(not(feature = "test-seams"))]
pub(crate) fn max_cells() -> usize {
    crate::scoped_lsa::SCOPED_LSA_MAX_CELLS
}

/// The cell budget a wing build on this thread must meet: the thread's scoped
/// override when one is set, else the production budget.
#[cfg(feature = "test-seams")]
pub(crate) fn max_cells() -> usize {
    MAX_CELLS_OVERRIDE.with(Cell::get).unwrap_or(crate::scoped_lsa::SCOPED_LSA_MAX_CELLS)
}

#[cfg(feature = "test-seams")]
thread_local! {
    static MAX_CELLS_OVERRIDE: Cell<Option<usize>> = const { Cell::new(None) };
}

/// Restores the override that was in force before its scope began, on a
/// normal exit and on a panic, so nested scopes unwind to their outer value.
#[cfg(feature = "test-seams")]
struct Restore(Option<usize>);

#[cfg(feature = "test-seams")]
impl Drop for Restore {
    fn drop(&mut self) {
        MAX_CELLS_OVERRIDE.with(|cell| cell.set(self.0));
    }
}

/// Runs `body` with the wing LSA cell budget set to `cells` on the calling
/// thread only; other threads keep their own budget.
#[cfg(feature = "test-seams")]
pub fn with_scoped_lsa_max_cells_on_this_thread<R>(cells: usize, body: impl FnOnce() -> R) -> R {
    let _restore = Restore(MAX_CELLS_OVERRIDE.with(|cell| cell.replace(Some(cells))));
    body()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_fits_at_the_budget() {
        assert!(matrix_fits(3, 4, 12));
    }

    #[test]
    fn matrix_refused_at_budget_plus_one() {
        assert!(!matrix_fits(3, 4, 11));
    }

    #[test]
    fn matrix_refused_on_overflow() {
        assert!(!matrix_fits(usize::MAX, 2, usize::MAX));
    }

    #[test]
    fn default_budget_is_the_production_value() {
        assert_eq!(max_cells(), 2_000_000);
        assert_eq!(crate::scoped_lsa::SCOPED_LSA_MAX_CELLS, 2_000_000);
    }

    #[cfg(feature = "test-seams")]
    #[test]
    fn scoped_budget_holds_only_inside_its_scope() {
        assert_eq!(max_cells(), 2_000_000);
        with_scoped_lsa_max_cells_on_this_thread(11, || {
            assert_eq!(max_cells(), 11);
            with_scoped_lsa_max_cells_on_this_thread(5, || {
                assert_eq!(max_cells(), 5);
            });
            assert_eq!(max_cells(), 11);
        });
        assert_eq!(max_cells(), 2_000_000);

        let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            with_scoped_lsa_max_cells_on_this_thread(11, || panic!("inside the scope"))
        }));
        assert!(unwound.is_err());
        assert_eq!(max_cells(), 2_000_000);
    }
}
