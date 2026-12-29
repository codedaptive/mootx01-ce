// CommunityResidentError.swift
// Errors thrown by CommunityResidentMain.makeCommunityDispatch.

// MARK: - makeCommunityDispatch error type

/// Errors thrown by `CommunityResidentMain.makeCommunityDispatch`.
public enum CommunityResidentError: Error {
    /// Opening the daemon's estate host failed while composing the dispatch.
    case estateOpenFailed(Error)
}
