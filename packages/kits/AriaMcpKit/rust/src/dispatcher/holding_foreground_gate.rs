use genius_locus_kit::{ForegroundGate, ForegroundTicket};
use serving_lib::JsonValue;

use super::foreground_ticket_due::foreground_ticket_due;

struct LeaveOnDrop<F: FnOnce() -> i64> {
    ticket: Option<ForegroundTicket>,
    now_millis: Option<F>,
}

impl<F: FnOnce() -> i64> Drop for LeaveOnDrop<F> {
    fn drop(&mut self) {
        if let (Some(ticket), Some(now_millis)) = (self.ticket.take(), self.now_millis.take()) {
            ticket.leave(now_millis());
        }
    }
}

pub(super) fn holding_foreground_gate<T>(
    gate: &ForegroundGate, method: &str, params: Option<&JsonValue>, now_millis: impl FnOnce() -> i64,
    body: impl FnOnce() -> T,
) -> T {
    if !foreground_ticket_due(method, params) {
        return body();
    }
    let _leave = LeaveOnDrop { ticket: Some(gate.enter()), now_millis: Some(now_millis) };
    body()
}
