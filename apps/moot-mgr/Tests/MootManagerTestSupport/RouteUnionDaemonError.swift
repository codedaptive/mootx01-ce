// RouteUnionDaemonError.swift
//
// The errors RouteUnionFakeDaemon's init throws.

import Foundation

enum RouteUnionDaemonError: Error {
    case socket
    case bind
}
