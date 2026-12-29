// codechi:test zut
use std::path::PathBuf;

use crate::community::served_community_handler::ServedCommunityHandler;

#[test]
fn new_served_handler_has_no_attached_dispatch() {
    let handler = ServedCommunityHandler::new(
        PathBuf::from("/nonexistent/served-community-handler/layout"),
        PathBuf::from("/nonexistent/served-community-handler/estate.sqlite"),
    );

    assert!(handler.attached().is_none());
}
