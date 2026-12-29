import Testing
@testable import mootx01

@Suite struct Mootx01OutputTests {
    @Test(arguments: ["empty", "custom", "default"])
    func printFormatting(_ row: String) {
        let recording = OutputRecording()
        Mootx01Output.$writer.withValue(recording.writer) {
            switch row {
            case "empty": mootx01.print()
            case "custom": mootx01.print("a", 1, separator: "-", terminator: "")
            default: mootx01.print("x")
            }
        }
        let expected = ["empty": "\n", "custom": "a-1", "default": "x\n"]
        #expect(recording.stdout == [expected[row, default: ""]])
        #expect(recording.stderr.isEmpty)
    }

    @Test func loggingWritesOnlyToStandardError() {
        let recording = OutputRecording()
        Mootx01Output.$writer.withValue(recording.writer) {
            mootx01.Logging.stderr.log("m")
        }
        #expect(recording.stdout.isEmpty)
        #expect(recording.stderr == ["m\n"])
    }

    @Test(arguments: [true, false])
    func standardErrorRouting(_ bound: Bool) {
        let recording = OutputRecording()
        var fallbackRan = false
        let result = Mootx01Output.$writer.withValue(bound ? recording.writer : nil) {
            Mootx01Output.standardError("e") { fallbackRan = true; return false }
        }
        #expect(result == bound)
        #expect(fallbackRan == !bound)
        #expect(recording.stderr == (bound ? ["e"] : []))
    }

    @Test func printWritersAreTaskLocal() async {
        let first = OutputRecording()
        let second = OutputRecording()
        let rendezvous = OutputRendezvous()
        async let a: Void = Mootx01Output.$writer.withValue(first.writer) {
            mootx01.print("a1")
            await rendezvous.meet()
            mootx01.print("a2")
        }
        async let b: Void = Mootx01Output.$writer.withValue(second.writer) {
            mootx01.print("b1")
            await rendezvous.meet()
            mootx01.print("b2")
        }
        _ = await (a, b)
        #expect(first.stdout == ["a1\n", "a2\n"])
        #expect(second.stdout == ["b1\n", "b2\n"])
        #expect(first.stderr.isEmpty && second.stderr.isEmpty)
    }
}
