// CognitionKitTelemetrySuite+VizGraphEstateTagTests.swift
//
// §5c: Keystones and ConstellationLens tag their VizGraph rows with the
// uppercase estate id.

import Foundation
import Testing
import IntellectusLib
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
@testable import CognitionKit
import CognitionKitTestSupport

extension CognitionKitTelemetrySuite {

    @Suite("§5c CognitionKitTelemetry — VizGraph rows carry the uppercase estate tag")
    struct VizGraphEstateTagTests {

        /// Reads whose `recallTunnels` answers wing "study" with a three-node
        /// chain of drawer-to-drawer tunnels (a → b → c) and any other wing
        /// with none.
        private func chainReads() -> RecipeEstateReadsFake {
            let tunnels = makeTestTunnels([("a", "b"), ("b", "c")], wing: "study")
            return RecipeEstateReadsFake(recallTunnels: { _, wing, restricted in
                wing == "study" && !restricted ? tunnels : []
            })
        }

        /// The `estate` tag of every metric named `name` in the sink.
        private func estateTags(_ sink: CapturingSink, named name: String) -> [String] {
            sink.metrics(named: name).compactMap {
                if case let .metric(_, _, tags, _) = $0 { return tags["estate"] }
                return nil
            }
        }

        /// Keystones tags its VizGraph centrality row with the estate id as
        /// uppercase hyphenated text (`uuidString`). Swift twin of the Rust gate
        /// keystones_viz_graph_estate_tag_is_uppercase
        /// (rust/tests/cognitionkit_telemetry_tests/viz_graph_estate_tag.rs).
        @Test("Keystones.run tags the VizGraph row with the uppercase estate id")
        func keystonesVizGraphEstateTagIsUppercase() async throws {
            try await withCognitionLock {
                let handle = makeTestHandle()
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                _ = try await Keystones.run(
                    reads: chainReads(), handle: handle, wing: "study", topK: 3, now: telemetryNow)

                let tags = estateTags(sink, named: "centrality.score")
                #expect(!tags.isEmpty, "keystones must emit a centrality.score row")
                for tag in tags {
                    #expect(tag == handle.estateUUID.uuidString,
                        "estate tag must be the uppercase UUID; got \(tag)")
                }
            }
        }

        /// Constellation tags its VizGraph community row with the estate id as
        /// uppercase hyphenated text (`uuidString`). Swift twin of the Rust gate
        /// constellation_viz_graph_estate_tag_is_uppercase
        /// (rust/tests/cognitionkit_telemetry_tests/viz_graph_estate_tag.rs).
        @Test("ConstellationLens.run tags the VizGraph row with the uppercase estate id")
        func constellationVizGraphEstateTagIsUppercase() async throws {
            try await withCognitionLock {
                let handle = makeTestHandle()
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                _ = try await ConstellationLens.run(
                    reads: chainReads(), handle: handle, wing: "study", now: telemetryNow)

                let tags = estateTags(sink, named: "community.assignment")
                #expect(!tags.isEmpty, "constellation must emit a community.assignment row")
                for tag in tags {
                    #expect(tag == handle.estateUUID.uuidString,
                        "estate tag must be the uppercase UUID; got \(tag)")
                }
            }
        }
    }
}
