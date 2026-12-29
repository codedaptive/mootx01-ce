// LensToolsTests.swift: the Lens tools suite. Its tests live in the
// LensToolsTests+<Topic>.swift extensions beside this file; the shared
// harness is in LensToolsTests+Support.swift.
//
// Coverage for the reasoning-lens operations on ARIA_MCP
// (LENS_DISCOVERABILITY_DECISION v2.0), dispatched by name end-to-end
// through the v2 dispatcher against a real in-memory GeniusLocusKit
// estate (no mocks). Representative dispatch
// coverage: a graph lens (keystones / tunnel_successor), a recall lens
// (trust_grounded_synthesis), the lens-refusal face
// (partial_cue_recall with an unknown anchor), and a two-estate
// comparison lens (moot_lens_divergence via comparison_estate_id routing).
//
// Also covers the sensitivity policy gate:
// moot_lens_node_motion and moot_estate_map are verified to honour the
// default BitmapEvaluator ceiling (SensitivityAtMost(.elevated)) —
// restricted and secret drawers are treated as not-found by both tools.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import CognitionKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

/// `.serialized`: every dispatch case opens live in-memory estates —
/// same discipline as RecipeToolsTests.
@Suite("Lens tools", .serialized)
struct LensToolsTests {}
