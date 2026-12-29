
use std::sync::mpsc::Receiver;

use crate::fall_back_woken::Woken;

pub fn wait_for_move(woken: Receiver<Woken>) {
    let _ = woken.recv();
}
