import Foundation

func addedTokenSplit(_ text: ArraySlice<Unicode.Scalar>, on tokens: [NuExtractQwenTokenizer.AddedToken])
    -> [(scalars: ArraySlice<Unicode.Scalar>, id: Int32?)] {
    guard !tokens.isEmpty else { return [(text, nil)] }
    func matches(_ token: NuExtractQwenTokenizer.AddedToken, at index: Int) -> Bool {
        index + token.scalars.count <= text.endIndex
            && text[index..<(index + token.scalars.count)].elementsEqual(token.scalars)
    }
    let byFirst = Dictionary(grouping: tokens, by: { $0.scalars[0] })
    let lstripTokens = tokens.filter(\.lstrip)
    var output: [(scalars: ArraySlice<Unicode.Scalar>, id: Int32?)] = []
    var plainStart = text.startIndex, index = text.startIndex
    var noLstripBefore = text.startIndex
    while index < text.endIndex {
        var best: (end: Int, token: NuExtractQwenTokenizer.AddedToken)?
        for token in byFirst[text[index]] ?? [] where matches(token, at: index) {
            if best == nil || index + token.scalars.count > best!.end { best = (index + token.scalars.count, token) }
        }
        if !lstripTokens.isEmpty, index >= noLstripBefore, text[index].properties.isWhitespace {
            var runEnd = index
            while runEnd < text.endIndex, text[runEnd].properties.isWhitespace { runEnd += 1 }
            var found = false
            for tokenStart in index...runEnd {
                for token in lstripTokens where matches(token, at: tokenStart) {
                    found = true
                    let end = tokenStart + token.scalars.count
                    if best == nil || end > best!.end { best = (end, token) }
                }
            }
            if !found { noLstripBefore = runEnd }
        }
        guard case (var end, let token)? = best else { index += 1; continue }
        if token.rstrip { while end < text.endIndex && text[end].properties.isWhitespace { end += 1 } }
        output.append((text[plainStart..<index], nil))
        output.append((text[index..<end], token.id))
        index = end; plainStart = end
    }
    output.append((text[plainStart..<text.endIndex], nil))
    return output
}
