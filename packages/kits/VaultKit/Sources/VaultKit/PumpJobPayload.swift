/// The QueueKit job payload: the fully-built `add_drawer` arguments for one
/// note. The envelope is already folded into `content`, so a resumed drain
/// needs nothing but this to complete the write. `Codable` so it serializes
/// into the job's opaque `payload` bytes.
struct PumpJobPayload: Codable, Sendable, Equatable {
    let wing: String
    let room: String
    let content: String
    let sourceFile: String
    let addedBy: String

    init(args: PalaceDrawerArgs) {
        self.wing = args.wing
        self.room = args.room
        self.content = args.content
        self.sourceFile = args.sourceFile
        self.addedBy = args.addedBy
    }

    /// The args reconstructed from the decoded payload, for the write call.
    var args: PalaceDrawerArgs {
        PalaceDrawerArgs(wing: wing, room: room, content: content, sourceFile: sourceFile, addedBy: addedBy)
    }
}
