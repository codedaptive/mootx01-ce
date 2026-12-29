enum DutyCensusMark: Sendable, Equatable {
    case paid(String)
    case refused(String)
    case held(String, WingLexiconHold)
    case unheld(String)
    case batchRan
}
