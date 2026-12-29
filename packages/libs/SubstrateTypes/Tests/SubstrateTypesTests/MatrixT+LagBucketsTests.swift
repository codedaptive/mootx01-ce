// MatrixT+LagBucketsTests.swift

import Testing
@testable import SubstrateTypes

extension MatrixTTests {

    @Test("lag-bucket boundaries map minutes to the log-spaced buckets")
    func lagBucketBoundaries() {
        #expect(MatrixT.lagBucket(forMinutes: 0) == nil)
        #expect(MatrixT.lagBucket(forMinutes: 1) == 0)
        #expect(MatrixT.lagBucket(forMinutes: 2) == 1)
        #expect(MatrixT.lagBucket(forMinutes: 3) == 1)
        #expect(MatrixT.lagBucket(forMinutes: 4) == 2)
        #expect(MatrixT.lagBucket(forMinutes: 15) == 3)
        #expect(MatrixT.lagBucket(forMinutes: 16) == 4)
        #expect(MatrixT.lagBucket(forMinutes: 127) == 6)
        #expect(MatrixT.lagBucket(forMinutes: 128) == 7)
        #expect(MatrixT.lagBucket(forMinutes: 255) == 7)
        #expect(MatrixT.lagBucket(forMinutes: 256) == nil)
        #expect(MatrixT.lagBucket(forMinutes: 1000) == nil)
    }
}
