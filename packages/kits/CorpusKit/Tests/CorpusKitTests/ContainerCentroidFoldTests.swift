import CorpusKit
import Testing

@Suite("Container centroid folds")
struct ContainerCentroidFoldTests {
    /// CORPUSKIT_SPEC I-7; twin: scoped_centroids_tests.rs centroid_fold_weights_spans_and_enforces_distinct_source_floor.
    @Test func centroidFoldWeightsSpansAndEnforcesDistinctSourceFloor() throws {
        let recovery = try ContainerCentroidFold.fromSources(
            nodeID: "recovery", modelID: "arctic", generation: 7,
            sourceSpans: ["a": [[1, 0], [1, 0], [1, 0]], "b": [[1, 0], [1, 0]], "c": [[1, 0], [1, 0]]])
        let operations = try ContainerCentroidFold.fromSources(
            nodeID: "operations", modelID: "arctic", generation: 7,
            sourceSpans: ["d": [[0, 1], [0, 1]], "e": [[0, 1]], "f": [[0, 1]], "g": [[0, 1]]])
        #expect(recovery.distinctSourceCount == 3 && recovery.spanCount == 7 && recovery.publishable)
        #expect(operations.distinctSourceCount == 4 && operations.spanCount == 5 && operations.publishable)
        let parent = try #require(try ContainerCentroidFold.parent(nodeID: "wing", children: [recovery, operations]))
        #expect(parent.distinctSourceCount == 7 && parent.spanCount == 12)
        #expect(parent.sum == zip(recovery.sum, operations.sum).map { $0 + $1 })
        #expect(parent.mean != zip(recovery.mean, operations.mean).map { ($0 + $1) / 2 })
        let undersized = try ContainerCentroidFold.fromSources(
            nodeID: "undersized", modelID: "arctic", generation: 7,
            sourceSpans: ["h": [[1, 0], [1, 0], [1, 0]], "i": [[0, 1], [0, 1], [0, 1]]])
        #expect(undersized.distinctSourceCount == 2 && undersized.spanCount == 6 && !undersized.publishable)
    }
}
