// Intent-atom layer (distill_plus_converter.py): the known-speaker label sets.

import Foundation

// MARK: - KNOWN_SPEAKERS
// Mirrors KNOWN_SPEAKERS in record_shape_classifier.py.
let knownSpeakersAtom: Set<String> = [
    "user", "assistant", "human", "system", "customer", "agent",
    "interviewer", "interviewee", "speaker", "participant",
]

// MARK: - KNOWN_USER_SPEAKERS / KNOWN_ANSWER_SPEAKERS
// Mirrors KNOWN_USER_SPEAKERS and KNOWN_ANSWER_SPEAKERS in distill_plus_converter.py.
let knownUserSpeakers: Set<String> = ["user", "human", "customer", "interviewer"]

let knownAnswerSpeakers: Set<String> = ["assistant", "agent", "system", "interviewee"]
