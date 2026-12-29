mod capabilities_const;

use capabilities_const::CAPABILITIES;

pub fn capabilities() -> &'static [&'static str] {
    CAPABILITIES.as_slice()
}
