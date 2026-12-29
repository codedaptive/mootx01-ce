// EncoderActivationTests.swift
//
// Design notes for the encoder activation suites. This file holds the
// constants suite; the others are in EncoderActivationEstateTests.swift,
// EncoderActivationPlacementTests.swift, CrossEncoderLifecycleTests.swift,
// crossEncoderTimingConstantsMatchTheSharedVector.swift,
// EncoderLaneOffTests.swift and EncoderComputeUnitsTests.swift.
//
// The `"encoder"` value of the `embedding_provider` manifest key and its
// failure contract: a device without the model directory (the default
// resolver) and a directory whose vocabulary hashes wrong both leave the
// estate with no encoder, log once, and never throw out of the open path;
// the Corpus ensemble stays the default (random-indexing-v1 alone). Plus the two companion
// manifest keys and their defaults.
//
// Failure modes: a factory error escaping `wireSubstores` (the provision
// would throw), the encoder being appended to the ensemble as if it were a
// provider, or a malformed `encoder_head` breaking the open instead of
// falling back to the default.
//
// The lane-off suite: an estate whose `encoder_models` registry holds no
// active row has its encoder lane OFF. The span-encode duty and the
// fact-vector pass retry activation without seeding, request no model,
// register no encoder and write no row under any model id (not the floor
// model, not the bundled one); the drawer and the fact stay owed and both
// drain lanes read `encoder off: no active encoder recorded`. Once the
// bundled row is seeded, the next retry requests exactly that model and the
// debt pays under it. Failure modes: a substitute model (the floor) encoding
// rows the estate never recorded, or a retry quietly reseeding the registry.
// The same suite pins the lane-off once-set (one entry per handle per open,
// cleared on close, never set for a handle not in the registry), a frozen
// open of an estate with no active row (nothing seeded, nothing requested),
// and an open handle whose registry read fails (`encoder off: active encoder
// record unreadable`).
//
// Storage: SQLite so the manifest key written in one lifecycle survives the
// close + re-provision that runs `wireSubstores` again (same pattern as
// EmbeddingProviderConsumptionTests). `lifetime: .ephemeral` keeps Ed25519
// identities out of the real Keychain.

import Testing
@testable import GeniusLocusKit

@Suite("Encoder activation — constants", .scratchDirectory)
struct EncoderActivationConstantTests {

    @Test("provider id and manifest keys are the wire strings")
    func wireStrings() {
        #expect(GeniusLocusKit.encoderProviderID == "encoder")
        #expect(GeniusLocusKit.encoderHeadMetaKey == "encoder_head")
        #expect(GeniusLocusKit.encoderBatchMetaKey == "encoder_batch")
        #expect(GeniusLocusKit.encoderHeadMetaKey != GeniusLocusKit.embeddingProviderMetaKey)
    }

    @Test("defaults are head 30 and batch 64 off iOS")
    func defaults() {
        #expect(GeniusLocusKit.defaultEncoderHead == 30)
#if os(iOS)
        #expect(GeniusLocusKit.defaultEncoderBatch == 16)
#else
        #expect(GeniusLocusKit.defaultEncoderBatch == 64)
#endif
    }
}
