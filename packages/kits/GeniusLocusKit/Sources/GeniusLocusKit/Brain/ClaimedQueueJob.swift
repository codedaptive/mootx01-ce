import QueueKit

/// One claimed queue job and the session that claimed it.
typealias ClaimedQueueJob = (job: Job, sessionID: SessionID)
