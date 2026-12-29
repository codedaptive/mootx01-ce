// feature_extractors/stream_source_flag.rs
//
// `StreamSourceFlag`.

// MARK: - Shared types

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum StreamSourceFlag {
    HealthKit       = 0b0000_0001,
    CoreLocation    = 0b0000_0010,
    EventKit        = 0b0000_0100,
    ScreenTime      = 0b0000_1000,
    SystemTelemetry = 0b0001_0000,
    LatticeLookup   = 0b0010_0000,
}
