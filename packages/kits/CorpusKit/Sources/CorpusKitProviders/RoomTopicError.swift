import Foundation

public enum RoomTopicError: Error, Sendable { case invalidRoomID, invalidCohort, generationMismatch }
