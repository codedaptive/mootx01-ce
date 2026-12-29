actor SecretSyncCustodyPersistenceProbe {
  enum Event: Sendable, Equatable {
    case checkpoint
    case insertSigning
    case insertAgreement
    case removeSigning
    case removeAgreement
  }

  private(set) var events: [Event] = []

  func record(_ event: Event) {
    events.append(event)
  }
}
