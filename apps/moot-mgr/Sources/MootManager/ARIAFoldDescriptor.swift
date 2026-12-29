// ARIAFoldDescriptor.swift
//
// The fold descriptor `StoredGraphPayload.folds` decodes.


import Foundation

struct ARIAFoldDescriptor: Decodable {
    let stableKey: String
    let communityKey: String
    let size: Int
    let dominantUdcCode: String?
    let x: Double
    let y: Double
    let z: Double
    let representativeIds: [String]
}
