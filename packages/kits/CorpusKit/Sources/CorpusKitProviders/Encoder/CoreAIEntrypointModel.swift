// CoreAIEntrypointModel.swift
//
// A Core AI encoder asset, loaded under the load policy on the compute unit
// the caller requests, with one static entrypoint per `InferenceShape` the
// asset carries (its `ShapeLadder`). The span encoder (Arctic) runs one
// asset; the cross encoder (MiniLM) runs two, embed and encode, each its own
// model.
//
// The policy (the Neural Engine rule: every Core AI encoder runs on the
// engine unless an operator chooses another unit through the estate's
// `encoder` setting; a fallback is allowed only when reported):
//
// 1. Load on the requested unit (`neural-engine` by default). An engine load
//    error Core AI marks transient (`Code=54 "Program load failed — no ANE
//    resources (transient; retry)"` is the measured one) is retried on the
//    engine by ModelRuntimeKit's same-rung retry after each
//    `EngineLoadPolicy.backoff` delay: three tries over about two seconds,
//    with no other rung tried between them.
// 2. When the requested unit refuses, load on the next unit of neural-engine,
//    gpu, cpu (`ComputePlacement.Unit.fallbackOrder`) and record why
//    (`ComputePlacement.fallback`). The seam's placement goes into the
//    activation log line and the estate status, and `CoreAIEntrypointActor`
//    (CoreAIEntrypointActor.swift) logs the fallback as a fault, so it is
//    never silent.
// 3. A model that requested the engine and is off it re-attempts the engine
//    before each lane that uses it (`reattemptEngine()`; the span-encode
//    duty, the fact-vector pass, a rerank), at most once a minute so a busy
//    engine does not add the retry wait to every recall. A re-attempt tries
//    the engine only: it never moves a model to the GPU. A model an operator
//    put on the GPU or the CPU is never pulled back to the engine.
// 4. `MOOTX01_ENCODER_UNIT=gpu` in the environment starts an engine request
//    at the GPU, with no engine attempt and no re-attempt, reported as a
//    fallback whose reason is that setting (`EngineLoadPolicy.gpuOnly`).
// 5. Step 2 is the default rule. In a process whose engine refusal rule is
//    `.wait` (ModelRuntimeKit's `ModelProcessPolicy`; `mootai` sets it,
//    mootx01 never does) an engine refusal ends the load instead, it and a
//    refused re-attempt are noted process-wide, and every GPU rung after one
//    is refused the same way.
//
// The SDK this builds against (macOS 27.0) publishes only
// `SpecializationOptions(preferredComputeUnitKind:)`; there is no public
// engine-only option. The one quiet override that is measured, an engine
// refusal Core AI answers by compiling for the GPU without an error, is read
// from this process's log (`CoreAIEngineGuard`) and refused like a thrown one
// (step 1); any other placement Core AI chooses is not visible here. The
// placement is the load path taken; a stack sample of the serving process is
// the proof of engine placement.
//
// Core AI specialises every entrypoint of the asset when the model loads.
// The load reads the shape ladder from the asset's function names of the
// form `[prefix]r<rows>_l<length>` (the prefix empty for the span asset,
// `embed_` or `encode_` for the cross encoder's two; the product ships six
// shapes per asset) and checks the smallest shape's inputs and output; an
// entrypoint's function is looked up on first use and kept, its inputs and
// output checked again then.

import Foundation
import ModelRuntimeKit
import CorpusKit

import CoreAI

/// The Core AI encoder model the seams run (`CoreAIEntrypointActor` over
/// Core AI's `AIModel` and `InferenceFunction`).
typealias CoreAIEntrypointModel = CoreAIEntrypointActor<AIModel, InferenceFunction>
