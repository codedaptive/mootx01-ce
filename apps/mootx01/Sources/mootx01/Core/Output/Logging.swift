// Logging.swift
//
// Shadows `AriaMCP.Logging` inside the mootx01 module so every unqualified
// `Logging.stderr.log` goes through `Mootx01Output`. Unbound, it is
// `AriaMCP.Logging.stderr.log`, which also feeds AriaMcpKit's own line observer.

import AriaMCP

enum Logging {
    static let stderr = Mootx01StderrLogger()
}
