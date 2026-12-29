// adjective.rs: the four adjective categories.

/// The four adjective categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adjective {
    State,
    Trust,
    Sensitivity,
    Exportability,
}

impl Adjective {
    pub const ALL: [Adjective; 4] = [
        Adjective::State,
        Adjective::Trust,
        Adjective::Sensitivity,
        Adjective::Exportability,
    ];
}
