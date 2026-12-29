// codechi:test rit
//! DirtyChainEvent construction and DirtyChainHub delivery.

use super::*;

// MARK: - DirtyChainEvent construction

#[test]
fn dirty_chain_event_construction() {
    let row_id = uuid::Uuid::new_v4();
    let parent_id = uuid::Uuid::new_v4();
    let grandparent_id = uuid::Uuid::new_v4();
    let hash = ContentHash::new([0xAB; 32]);

    let event = DirtyChainEvent {
        changed_row_id: row_id,
        parent_node_id: parent_id,
        grandparent_node_id: grandparent_id,
        content_hash: hash,
        table: "drawers".to_string(),
    };

    assert_eq!(event.changed_row_id, row_id);
    assert_eq!(event.parent_node_id, parent_id);
    assert_eq!(event.grandparent_node_id, grandparent_id);
    assert_eq!(event.content_hash, hash);
    assert_eq!(event.table, "drawers");
}

// MARK: - DirtyChainHub delivery

#[test]
fn dirty_chain_hub_delivers_events() {
    let hub = Arc::new(DirtyChainHub::new());
    let rx = hub.subscribe();

    let event = DirtyChainEvent {
        changed_row_id: uuid::Uuid::new_v4(),
        parent_node_id: uuid::Uuid::new_v4(),
        grandparent_node_id: uuid::Uuid::new_v4(),
        content_hash: ContentHash::new([0x01; 32]),
        table: "test".to_string(),
    };

    hub.emit(event.clone());

    let received = rx.recv().unwrap();
    assert_eq!(received.changed_row_id, event.changed_row_id);
    assert_eq!(received.table, "test");
}
