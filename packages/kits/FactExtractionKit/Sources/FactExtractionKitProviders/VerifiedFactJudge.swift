import CryptoKit
import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// A model judge whose package files are verified again before its model
/// loads. A Core AI judge compiles its assets on its first call, which can come
/// long after `FactJudgePackage` hashed them (the runtime builds one of these
/// per load, so a reload after an idle unload is a first call too), so the
/// first call hashes every pinned file before `inner` compiles; on a difference
/// `inner` is never called, and that call and every later one fail.
public actor VerifiedFactJudge: FactJudge {
    /// The model judge this wraps.
    public nonisolated let inner: any FactJudge
    private let verify: @Sendable () throws -> Void
    private var verified = false
    private var refusal: FactExtractionError?

    /// Wraps `inner`; `verify` hashes the package files against their pins.
    public init(_ inner: any FactJudge, verify: @escaping @Sendable () throws -> Void) {
        self.inner = inner; self.verify = verify
    }

    /// `inner`'s verdict, once the package files are verified before the load.
    ///
    /// - Throws: `inner`'s errors, and `FactExtractionError.invalidRequest`
    ///   when the files differ from their pins before the model loaded.
    public func judge(_ candidate: FactJudgeCandidate, spanText: String, source: FactSourceAccess) async throws -> FactJudgment {
        if let refusal { throw refusal }
        if !verified {
            // `verify` is synchronous, so no other call on this actor runs
            // between the check and `verified`: none reaches `inner` unchecked.
            do { try verify() } catch {
                let failure = FactExtractionError.invalidRequest("judge package files changed before the model loaded")
                refusal = failure
                throw failure
            }
            verified = true
        }
        return try await inner.judge(candidate, spanText: spanText, source: source)
    }
}
