import Foundation

actor ProxyFrameWriter {
    private let sink: any StdoutFrameSink

    init(sink: any StdoutFrameSink) {
        self.sink = sink
    }

    func write(_ data: Data) async {
        var out = data
        if out.last != 0x0A { out.append(0x0A) }
        await sink.write(out)
    }
}
