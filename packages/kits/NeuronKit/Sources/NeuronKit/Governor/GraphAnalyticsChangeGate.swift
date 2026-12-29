// GraphAnalyticsChangeGate.swift
//
// The change gate of the governor's graph-analytics duty (NEURONKIT_SPEC: a due
// scan runs on the first tick, then only when the estate changed since it last ran).

actor GraphAnalyticsChangeGate {
    private var recordedSignature: String?

    func admit(_ signature: String) -> Bool {
        guard signature != recordedSignature else { return false }
        recordedSignature = signature
        return true
    }
}
