// FDCSignatureSources.swift

import Foundation

/// Source-owned signature terms for one FDC code. These remain separate at
/// runtime so label/title/article evidence can be weighted without treating
/// inherited ancestor terms as proof for a narrow heading.
public struct FDCSignatureSources: Sendable {
    public let label: Set<String>
    public let alias: Set<String>
    public let title: Set<String>
    public let article: Set<String>

    public init(label: Set<String>, alias: Set<String>, title: Set<String>, article: Set<String>) {
        self.label = label
        self.alias = alias
        self.title = title
        self.article = article
    }
}
