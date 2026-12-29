/// Breaches of the key never reaching a stream. The full key hex and its first eight digits must
/// appear on neither stdout nor stderr.
public func keyLeakBreaches(_ label: String, _ run: ConvertRun, keyHex: String) -> [String] {
    var needles = [keyHex]
    if keyHex.count > 8 {
        needles.append(String(keyHex.prefix(8)))
    }
    var breaches: [String] = []
    for (stream, text) in [("stdout", run.stdoutText), ("stderr", run.stderrText)] {
        for needle in needles where !needle.isEmpty && text.contains(needle) {
            breaches.append("\(label): \(stream) carries the key text \(needle.debugDescription)")
        }
    }
    return breaches
}
