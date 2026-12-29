// CoreAITwoAssetNames.swift
//
// The file and function names of a two-asset Core AI export: the one place
// that naming lives, so every two-asset loader reads it from here.
//
// Why two assets: the Neural Engine takes the token ids as Float16 digit
// planes (`input_hi`, `input_lo`; `TokenIDSplit.hiLo`), so the export splits the
// model into an embed program (the digit planes and segment ids to
// `embeddings`) and an encode program (`embeddings` and the attention mask to
// `logits`), and aimodel packages each program as its own asset. The two
// ship as two `.aimodel` files beside `vocab.txt`, and the loader chains
// them: embed's `embeddings` output is encode's input.

import Foundation
import CorpusKit

/// The two `.aimodel` file names of a two-asset export, and their functions'
/// name prefixes.
struct CoreAITwoAssetNames: Equatable, Sendable {
    /// What the embed asset's function names carry before `r<rows>_l<length>`.
    static let embedFunctionPrefix = "embed_"
    /// What the encode asset's function names carry before `r<rows>_l<length>`.
    static let encodeFunctionPrefix = "encode_"

    /// `<artifactName>-embed.aimodel`.
    let embed: String
    /// `<artifactName>-encode.aimodel`.
    let encode: String

    init(artifactName: String) {
        embed = artifactName + "-embed.aimodel"
        encode = artifactName + "-encode.aimodel"
    }

    /// The two assets in `directory`.
    ///
    /// - Throws: `EncoderError.modelUnavailable` naming the path of the first
    ///   asset that is missing (embed is checked first).
    func locate(in directory: URL) throws -> (embed: URL, encode: URL) {
        let embedURL = directory.appendingPathComponent(embed, isDirectory: true)
        let encodeURL = directory.appendingPathComponent(encode, isDirectory: true)
        for url in [embedURL, encodeURL] where !FileManager.default.fileExists(atPath: url.path) {
            throw EncoderError.modelUnavailable("\(url.path): missing")
        }
        return (embedURL, encodeURL)
    }
}
