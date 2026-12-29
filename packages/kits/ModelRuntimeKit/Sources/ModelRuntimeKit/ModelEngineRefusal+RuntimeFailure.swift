import Foundation

extension ModelEngineRefusal {
    /// The `RuntimeFailure` an engine refusal reaches a backend's caller as, on every load path and on a
    /// classify or generate run (MODELRUNTIMEKIT_SPEC § The compute ladder). This is the one mapping.
    var runtimeFailure: RuntimeFailure { .resourceDenied }
}
