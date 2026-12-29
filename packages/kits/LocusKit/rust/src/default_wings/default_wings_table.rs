// One data table: the seven default wings, kept whole so their order and hint text stay in lockstep with the other port.

use super::WingDefinition;

/// The seven default wings seeded at provision time.
///
/// The first entry is the default wing (`DEFAULT_WING_NAME`). Order and hint text
/// must stay identical to the other port's declaration.
pub const DEFAULT_WINGS: &[WingDefinition] = &[
    WingDefinition {
        name: "Agentic Memory",
        hint: "The AI's own observations, inferences, decisions, session learnings.",
    },
    WingDefinition {
        name: "User Canon",
        hint: "Explicit user directives, preferences, corrections, standing orders — authoritative; the AI weights these above its own inferences and does not silently overwrite them.",
    },
    WingDefinition {
        name: "Source Corpus",
        hint: "Imported / ingested documents, books, reference material — external grounding, not the AI's beliefs.",
    },
    WingDefinition {
        name: "Personal",
        hint: "The user's personal-life domain.",
    },
    WingDefinition {
        name: "Professional",
        hint: "The user's work domain.",
    },
    WingDefinition {
        name: "Projects",
        hint: "Active project / workspace context.",
    },
    WingDefinition {
        name: "Temp",
        hint: "Scratch / ephemeral. Aggressively dream-aged (decay knob scoped to this wing).",
    },
];
