//! `order_reducer`: the order view of a body.

use super::build_views::build_views;

pub fn order_reducer(body: &str, query: &str) -> String {
    build_views(body, query, usize::MAX)
        .unwrap()
        .ordered
        .full_text
}
