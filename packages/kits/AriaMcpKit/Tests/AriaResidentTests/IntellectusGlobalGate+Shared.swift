// IntellectusGlobalGate+Shared.swift: the module-wide gate tests lock before touching the global
// Intellectus facade (see IntellectusGlobalGate.swift).

let intellectusGlobalGate = IntellectusGlobalGate.shared
