// NeuronKitLogging.swift
// The OSLog subsystem for NeuronKit's loggers, defaulting to com.mootx01.kit.
//
// A host may set it once before any NeuronKit work. Each logger binds the
// subsystem at first use of its file.

public enum NeuronKitLogging {
    /// The OSLog subsystem for every `Logger` NeuronKit creates.
    ///
    /// A host may set this once during startup, before any NeuronKit work.
    /// Each logger binds the subsystem at first use of its file; changing this
    /// value does not reconfigure loggers that are already bound.
    /// The default is `com.mootx01.kit`, the fleet subsystem for Swift OSLog.
    public nonisolated(unsafe) static var subsystem = "com.mootx01.kit"
}
