pub trait HeartbeatTimer {
    fn wait_tick(&mut self) -> bool;
}
