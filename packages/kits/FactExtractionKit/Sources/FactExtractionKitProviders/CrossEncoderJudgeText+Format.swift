import Foundation

extension CrossEncoderJudgeText {
    /// The format's `checker_text.split_sentences`: each line (split at
    /// U+000A only, on scalars, so "\r\n" leaves its "\r" to the strip) cut into
    /// sentences, each piece Python-stripped and dropped when empty, with a
    /// "\n" item between lines; [] when no item but "\n" is left.
    /// `.chunkmaxV1` cuts after `.`, `!` or `?` at a run of Python white space
    /// (`lineSentences`); `.chunkmaxV2` cuts there too, and after `。`, `！`, `？`
    /// or `；` at zero or more white space (`chunkmaxV2LineSentences`).
    public static func splitSentences(_ text: String, format: CrossEncoderPromptFormat) -> [String] {
        let cut = format == .chunkmaxV1 ? lineSentences : chunkmaxV2LineSentences
        var out: [String] = []
        for line in text.unicodeScalars.split(separator: "\n", omittingEmptySubsequences: false) {
            out += cut(Array(line)).map(BonsaiJudgeText.pythonStrip).filter { !$0.isEmpty }
            out.append("\n")
        }
        out.removeLast()
        return out.contains { $0 != "\n" } ? out : []
    }

    /// `re.split(r'(?<=[.!?])\s+|(?<=[。！？；])\s*', line)` with Python's `\s`
    /// (`str.isspace`): each ender stays on its sentence, the white space after
    /// it is dropped, and a full-width ender cuts with no white space after it
    /// (so `a。。b` is three pieces). U+FF0E `．` and other full-width marks do
    /// not cut.
    static func chunkmaxV2LineSentences(_ line: [Unicode.Scalar]) -> [String] {
        var pieces: [String] = [], start = 0, index = 1
        while index < line.count {
            let ender = line[index - 1]
            let cuts = "。！？；".unicodeScalars.contains(ender)
                || (".!?".unicodeScalars.contains(ender) && BonsaiJudgeText.isPythonSpace(line[index]))
            guard cuts else {
                index += 1
                continue
            }
            pieces.append(String(String.UnicodeScalarView(line[start..<index])))
            while index < line.count, BonsaiJudgeText.isPythonSpace(line[index]) { index += 1 }
            start = index
            // The scalar at `index` follows white space or the ender just cut at, so the next cut is past it.
            index += 1
        }
        pieces.append(String(String.UnicodeScalarView(line[start...])))
        return pieces
    }
}
