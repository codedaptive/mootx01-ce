extension ModelsManifest.Entry {
    var weightsDigest: Substring {
        weightsID.drop(while: { $0 != "@" }).dropFirst()
    }
}
