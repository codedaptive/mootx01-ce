// CommunityLANCoordinator+IOLimits.swift
//
// The LAN listener's I/O limits: how long one client may take to send its request
// and to read its answer, and how many connections are served at once. They keep a
// client that stops sending or stops reading from holding up anyone but itself.

extension CommunityLANCoordinator {
    /// Seconds a client has to send its request, counted from the accept, and to read
    /// its answer, counted from the route returning. 15 matches the manager lane's
    /// request and write deadlines (`ManagerLaneListener.requestDeadlineSeconds` and
    /// `responseWriteDeadlineSeconds`); a LAN request is one small GET, so a client
    /// that has not sent it or read the answer by then has stalled.
    public static let ioDeadlineSeconds = 15

    /// Connections served at once. Each holds a thread for at most its deadlines plus its route time, so
    /// the limit caps the threads stalled clients can hold; 16 matches the manager
    /// lane's `ManagerLaneListener.maximumConnections`. A connection past it is
    /// answered 503 busy and closed.
    static let maximumConnections = 16
}
