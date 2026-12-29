// codechi:test zut
// heap_tests.rs: unit tests of the top-k heap's reservation and tie-break.

use super::top_k_heap::TopKHeap;

#[test]
fn huge_limit_reserves_population_and_keeps_every_candidate() {
    let mut heap = TopKHeap::new(usize::MAX, 3);
    assert_eq!(heap.entries.capacity(), 4);
    let mut threshold = 0;
    heap.offer(2, 100, &mut threshold);
    heap.offer(0, 200, &mut threshold);
    heap.offer(1, 300, &mut threshold);
    assert_eq!(threshold, 0);
    assert_eq!(heap.sorted(), vec![(1, 300), (0, 200), (2, 100)]);
}

#[test]
fn smaller_limit_preserves_capacity_and_tie_break() {
    let mut heap = TopKHeap::new(2, 4);
    assert_eq!(heap.entries.capacity(), 3);
    let mut threshold = 0;
    heap.offer(3, 100, &mut threshold);
    heap.offer(2, 100, &mut threshold);
    heap.offer(1, 100, &mut threshold);
    heap.offer(0, 200, &mut threshold);
    assert_eq!(threshold, 100);
    assert_eq!(heap.sorted(), vec![(0, 200), (1, 100)]);
}
