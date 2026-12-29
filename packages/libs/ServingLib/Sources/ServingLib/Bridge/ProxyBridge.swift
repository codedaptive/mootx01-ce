import Foundation

public struct ProxyBridge: Sendable {
    let endpoint: URL
    let transport: any ServingFrameTransport
    let writer: ProxyFrameWriter
    let profile: ServingProfile
    private let input: any StdinFrameSource
    private let log: any StderrLineSink
    private let maxConcurrent: Int

    public init(
        endpoint: URL,
        transport: any ServingFrameTransport,
        input: any StdinFrameSource,
        output: any StdoutFrameSink,
        log: any StderrLineSink,
        profile: ServingProfile,
        maxConcurrent: Int = 16
    ) {
        self.endpoint = endpoint
        self.transport = transport
        self.writer = ProxyFrameWriter(sink: output)
        self.profile = profile
        self.input = input
        self.log = log
        self.maxConcurrent = maxConcurrent
    }

    public func run() async {
        let gate = ProxyConcurrencyGate(maxConcurrent: maxConcurrent)
        var buffer = Data()
        var discarding = false
        await withDiscardingTaskGroup { group in
            while true {
                let chunk = await input.nextChunk()
                if chunk.isEmpty { break }
                buffer.append(chunk)
                for frame in takeFrames(from: &buffer, discarding: &discarding) {
                    await submit(frame, to: &group, gate: gate)
                }
                if buffer.count > proxyMaxFrameBytes {
                    if !discarding { logOversizeDrop() }
                    buffer = Data()
                    discarding = true
                }
            }
            if !discarding, let frame = acceptFrame(buffer) {
                await submit(frame, to: &group, gate: gate)
            }
        }
    }

    private func submit(_ frame: Data, to group: inout DiscardingTaskGroup, gate: ProxyConcurrencyGate) async {
        await gate.acquire()
        group.addTask {
            await forward(frame)
            await gate.release()
        }
    }

    private func takeFrames(from buffer: inout Data, discarding: inout Bool) -> [Data] {
        var frames: [Data] = []
        while let newlineIndex = buffer.firstIndex(of: 0x0A) {
            let raw = buffer.subdata(in: buffer.startIndex..<newlineIndex)
            buffer.removeSubrange(buffer.startIndex...newlineIndex)
            if discarding {
                discarding = false
                continue
            }
            if let frame = acceptFrame(raw) { frames.append(frame) }
        }
        return frames
    }

    private func acceptFrame(_ raw: Data) -> Data? {
        if raw.count > proxyMaxFrameBytes {
            logOversizeDrop()
            return nil
        }
        var frame = raw
        while frame.last == 0x0D { frame.removeLast() }
        return frame.isEmpty ? nil : frame
    }

    private func logOversizeDrop() {
        log.writeLine("\(profile.productName) proxy: frame exceeds \(proxyMaxFrameBytes) byte limit, dropped")
    }
}
