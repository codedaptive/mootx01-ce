#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeakMethod {
    RuMaxrss,
    PhysFootprint,
    VmHwm,
    PeakWorkingSet,
}

impl PeakMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RuMaxrss => "ru_maxrss",
            Self::PhysFootprint => "phys_footprint",
            Self::VmHwm => "vm_hwm",
            Self::PeakWorkingSet => "peak_working_set",
        }
    }

    pub fn platform_default() -> Self {
        match std::env::consts::OS {
            "macos" => Self::PhysFootprint,
            "linux" => Self::VmHwm,
            "windows" => Self::PeakWorkingSet,
            _ => Self::RuMaxrss,
        }
    }
}
