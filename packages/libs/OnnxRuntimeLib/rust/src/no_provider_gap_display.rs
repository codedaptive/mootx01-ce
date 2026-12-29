use crate::NoProviderGap;

impl std::fmt::Display for NoProviderGap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "no {} provider in this library", self.unit.label())
    }
}

#[cfg(test)]
#[path = "no_provider_gap_display_tests.rs"]
mod tests;
