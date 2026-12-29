use std::time::Duration;

use serving_lib::{HeartbeatTimer, SSE_HEARTBEAT_INTERVAL_MS};

use super::sleeping_heartbeat_timer::SleepingHeartbeatTimer;

impl HeartbeatTimer for SleepingHeartbeatTimer {
    fn wait_tick(&mut self) -> bool {
        std::thread::sleep(Duration::from_millis(SSE_HEARTBEAT_INTERVAL_MS));
        true
    }
}
