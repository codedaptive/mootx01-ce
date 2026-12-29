use crate::Adjective;

impl Adjective {
    /// All four categories, in declaration order.
    pub const ALL: [Adjective; 4] = [
        Adjective::State, Adjective::Trust, Adjective::Sensitivity, Adjective::Exportability,
    ];

    /// The wire string for this adjective category.
    pub fn as_str(self) -> &'static str {
        match self {
            Adjective::State         => "state",
            Adjective::Trust         => "trust",
            Adjective::Sensitivity   => "sensitivity",
            Adjective::Exportability => "exportability",
        }
    }
}

#[cfg(test)]
#[path = "adjective_impl_tests.rs"]
mod tests;
