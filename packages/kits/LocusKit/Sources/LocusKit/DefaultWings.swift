// DefaultWings.swift — Seven seeded default wings and their hint content.

import Foundation
//
// Wings are the provenance/role axis. A fresh estate seeds these
// seven wings, each with a hint memory in the normal `AI_Charter_Hint` room
// that describes the wing's role. The set is a suggestion, not a constraint —
// callers may create any wing; these seven are seeded at provision time to
// orient a fresh agent.
//
// The wing definition is `WingDefinition` (WingDefinition.swift); the default
// wing name, the hint room and the hint drawer constants each have their own
// file (defaultWingName.swift, hintRoom.swift, hintUDCCode.swift,
// hintAddedBy.swift, charterSeedDate.swift, charterDrawerID.swift).

// MARK: - Default wing set

/// The seven default wings seeded at estate provision.
///
/// These are **suggestions**, not a fixed schema. The AI may create any
/// additional wing; nothing enforces this set as the complete list.
/// Wing order here is not significant — estates are indexed by wing name,
/// not position.
public let defaultWings: [WingDefinition] = [
    WingDefinition(
        name: "Agentic Memory",
        hint: "The AI's own observations, inferences, decisions, session learnings."
    ),
    WingDefinition(
        name: "User Canon",
        hint: "Explicit user directives, preferences, corrections, standing orders — authoritative; the AI weights these above its own inferences and does not silently overwrite them."
    ),
    WingDefinition(
        name: "Source Corpus",
        hint: "Imported / ingested documents, books, reference material — external grounding, not the AI's beliefs."
    ),
    WingDefinition(
        name: "Personal",
        hint: "The user's personal-life domain."
    ),
    WingDefinition(
        name: "Professional",
        hint: "The user's work domain."
    ),
    WingDefinition(
        name: "Projects",
        hint: "Active project / workspace context."
    ),
    WingDefinition(
        name: "Temp",
        hint: "Scratch / ephemeral. Aggressively dream-aged (decay knob scoped to this wing)."
    ),
]
