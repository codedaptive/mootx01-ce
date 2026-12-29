// codechi:test zut
use super::*;

#[test]
fn batch_paid_between_pages_does_not_skip_good_drawers() {
    let (store, ids) = subject_debt_paying_storage::subject_debt_paying_storage(6, 1, 0);
    let actual: Vec<_> = store.subject_debt_batch_for_producer(4, &[], None).unwrap().into_iter().map(|d| d.id).collect();
    assert_eq!(actual, vec![ids[2].clone(), ids[3].clone(), ids[4].clone(), ids[5].clone()]);
}
