import Foundation

/// The score byte (contract C16 v3; FACTEXTRACTIONKIT_SPEC § Finder router,
/// item 3): a probability stored as one byte on the logit scale,
/// `byte(p) = round(255 * (clamp(logit(p), -8, 8) + 8) / 16)`, encoded with
/// the 255 boundary probabilities `p_k = sigmoid((k + 0.5) * 16 / 255 - 8)`:
/// the byte is the number of boundaries at or below `p`, so a `p` exactly on a
/// boundary rounds up. Encoding needs no logarithm, only 8 compares. The
/// boundaries are the conformance vector `Tests/Conformance/signal_quant_v1.json`,
/// which both ports match bit for bit. The Rust twin is `signal_byte` in
/// `rust/src/fact_router.rs`.
public enum FactSignalQuant {
    /// `p_k` for k = 0...254, ascending, as IEEE-754 bit patterns copied from
    /// the shared vector (written by `signal_quant_v1.py` with Python's
    /// `1 / (1 + exp(-x))`, `x = (k + 0.5) * 16 / 255 - 8`). They are constants
    /// rather than computed because each platform's `exp` differs from the
    /// lab's in the last bits, and a byte must not.
    public static let boundaries: [Double] = boundaryBits.map(Double.init(bitPattern:))
    private static let boundaryBits: [UInt64] = [
        0x3f36ad7cadd92e0f, 0x3f382548fe894568, 0x3f39b56651ab8e3a, 0x3f3b5f671f7fb2de,
        0x3f3d24f7da82c2eb, 0x3f3f07e09b2ea7b8, 0x3f4085037384e72a, 0x3f4196b7ca5f53b3,
        0x3f42ba206786ab59, 0x3f43f0621c431100, 0x3f453ab4990c7c86, 0x3f469a63a352ec4c,
        0x3f4810d05eed744e, 0x3f499f72ac680a07, 0x3f4b47da9d7a4716, 0x3f4d0bb20104a7cc,
        0x3f4eecbe080610d1, 0x3f507670828855c9, 0x3f51870e23edbaf9, 0x3f52a9490b529c74,
        0x3f53de43e39b00b1, 0x3f552733fcb2d7ec, 0x3f5685627a946009, 0x3f57fa2d972004dc,
        0x3f598709f7e272e7, 0x3f5b2d8418f46d34, 0x3f5cef41ce2f4f34, 0x3f5ece03dc00f358,
        0x3f6065d3d49cfaa0, 0x3f61751485a0f24a, 0x3f6295d21716f797, 0x3f63c92bcd23dc4c,
        0x3f6510532c51b559, 0x3f666c8d1c3ab64a, 0x3f67df331b74bb15, 0x3f6969b485a6dfdb,
        0x3f6b0d97ecbad2e8, 0x3f6ccc7c86238679, 0x3f6ea81bad3a6b00, 0x3f7051253ddda2bb,
        0x3f715e7dbcb66b97, 0x3f727d203204dbbe, 0x3f73ae2608405ae7, 0x3f74f2ba33534dee,
        0x3f764c1a3c39f347, 0x3f77bb975af3d9ec, 0x3f7942979f52a7d2, 0x3f7ae297292d87c1,
        0x3f7c9d29707b84b9, 0x3f7e73fa9dd00fb7, 0x3f80346879d5cd45, 0x3f813ec72483204f,
        0x3f825a18cab5c188, 0x3f83876c4775dd89, 0x3f84c7e0ad08cd73, 0x3f861ca625f7b06d,
        0x3f8786fedf1bd491, 0x3f89083ffa983cf3, 0x3f8aa1d28b91c22d, 0x3f8c55349a5df6d2,
        0x3f8e23fa30c3ba5e, 0x3f9007e736e3680b, 0x3f910d3a5028b6d6, 0x3f9222e4b3f1888a,
        0x3f9349e1ed1d4056, 0x3f94833b565c9330, 0x3f95d008afffb96d, 0x3f973170b5fe0dfa,
        0x3f98a8a9b52d2b21, 0x3f9a36fa1e728d3a, 0x3f9bddb9168b577f, 0x3f9d9e4f00d1d183,
        0x3f9f7a36032f7178, 0x3fa0b97d4096570a, 0x3fa1c51dc5e6b20b, 0x3fa2e0d5a1d0b4b7,
        0x3fa40d8795129683, 0x3fa54c202f9f2c2e, 0x3fa69d95e3a66f26, 0x3fa802e90af93cb7,
        0x3fa97d23dcad2de0, 0x3fab0d5a50b9020e, 0x3facb4a9ef163fb1, 0x3fae743987ca6523,
        0x3fb0269c688942b6, 0x3fb1206ff4647317, 0x3fb228375aff6c98, 0x3fb33e9613d7c515,
        0x3fb46432a6b282da, 0x3fb599b62354e3d2, 0x3fb6dfcb8318acd9, 0x3fb8371ef2e26ac5,
        0x3fb9a05d041bc3fb, 0x3fbb1c31c37bcd9c, 0x3fbcab47b49cde3b, 0x3fbe4e46b1a40fe7,
        0x3fc002e95749f6ed, 0x3fc0e9453025659f, 0x3fc1da82e3d367cd, 0x3fc2d6ea50eb222f,
        0x3fc3debe5fbcfbff, 0x3fc4f23c22786087, 0x3fc61199eb7255e7, 0x3fc73d065b80c5e0,
        0x3fc874a76acaf737, 0x3fc9b8996edf04c7, 0x3fcb08ee214b2f06, 0x3fcc65abaa6538c2,
        0x3fcdcecbb44d9b31, 0x3fcf443a8a93d2c2, 0x3fd062eb2593ce89, 0x3fd129b716b9ecd4,
        0x3fd1f660f24b08c3, 0x3fd2c8c090ce7d0b, 0x3fd3a0a59d465bf6, 0x3fd47dd77d4b19b8,
        0x3fd560154fbad679, 0x3fd6471603a5c05f, 0x3fd7328888bcff5e, 0x3fd822141a13b66d,
        0x3fd91558a37c5a3e, 0x3fda0bef413b4e0f, 0x3fdb056ad92e9cbb, 0x3fdc0158cbeea48e,
        0x3fdcff41bbd20f18, 0x3fddfeaa672e14fe, 0x3fdeff1492a8769b, 0x3fe0000000000000,
        0x3fe08075b6abc4b2, 0x3fe100aacc68f57f, 0x3fe1805f2216f872, 0x3fe1ff539a08adba,
        0x3fe27d4a9368b1a5, 0x3fe2fa085f6258f9, 0x3fe37553ae41d2e1, 0x3fe3eef5f2f624c9,
        0x3fe466bbbba18052, 0x3fe4dc74fe2d1fcf, 0x3fe54ff5582294c1, 0x3fe5c114415a7325,
        0x3fe62fad315cd206, 0x3fe69b9fb798c17a, 0x3fe704cf86da7b9f, 0x3fe76b2474a30996,
        0x3fe7ce8a6d3618bb, 0x3fe82ef15d5b0b4f, 0x3fe88c4d12ec9932, 0x3fe8e6951566b1d1,
        0x3fe93dc477ad343f, 0x3fe991d9a4483ecf, 0x3fe9e2d6254d4232, 0x3fea30be691fce88,
        0x3fea7b9985236a86, 0x3feac370f761e7de, 0x3feb08506810c0fe, 0x3feb4a456bc53776,
        0x3feb895f470b260e, 0x3febc5aeb3f6a698, 0x3febff45aa2d8245, 0x3fec363729cb7e02,
        0x3fec6a97096c6438, 0x3fec9c79c790864b, 0x3feccbf45f7c8780, 0x3fecf91c21a3b2a8,
        0x3fed24068f9cea65, 0x3fed4cc93b956385, 0x3fed7379ab29afa5, 0x3fed982d3d85075d,
        0x3fedbaf914a0126c, 0x3feddbf20173719d, 0x3fedfb2c72eed7a9, 0x3fee18bc678359ae,
        0x3fee34b5610e9c06, 0x3fee4f2a5af46fe0, 0x3fee682dc2352d21, 0x3fee7fd16f506c34,
        0x3fee9626a1c5990d, 0x3feeab3dfd060d3d, 0x3feebf2786aed698, 0x3feed1f2a5e2f4b4,
        0x3feee3ae23a194e0, 0x3feef4682bf69a8f, 0x3fef042e4fe68475, 0x3fef130d87f97174,
        0x3fef2112374ba543, 0x3fef2e482f0c6b97, 0x3fef3abab25696a8, 0x3fef46747a500f90,
        0x3fef517fba800235, 0x3fef5be6254d1b67, 0x3fef65b0f09715fd, 0x3fef6ee8da6073bc,
        0x3fef77962d7eba4a, 0x3fef7fc0c648e4bf, 0x3fef8770173cf116, 0x3fef8eab2d968824,
        0x3fef9578b5d1b8f8, 0x3fef9bdf00159f0b, 0x3fefa1e4048390ad, 0x3fefa78d6768213e,
        0x3feface07d4bdccb, 0x3fefb1e24ee2288b, 0x3fefb6979cd528fa, 0x3fefbb04e36df37f,
        0x3fefbf2e5e18a8ca, 0x3fefc3180ac45fe1, 0x3fefc6c5ad1f08f6, 0x3fefca3ad1ada4f0,
        0x3fefcd7ad0c15ab1, 0x3fefd088d14a184d, 0x3fefd367cb878c19, 0x3fefd61a8b995964,
        0x3fefd8a3b3ef7f4a, 0x3fefdb05bf9bf648, 0x3fefdd4304869329, 0x3fefdf5db58444bb,
        0x3fefe157e452c596, 0x3fefe3338379dc79, 0x3fefe4f26813452d, 0x3fefe6964b7a5920,
        0x3fefe820cce48b45, 0x3fefe99372e3c549, 0x3fefeaefacd3ae4a, 0x3fefec36d432dc24,
        0x3fefed6a2de8e908, 0x3fefee8aeb7a5f0d, 0x3fefef9a2c2b6306, 0x3feff098fe11ff86,
        0x3feff1885f18e859, 0x3feff2693df385c9, 0x3feff33c7b040ec7, 0x3feff402e9346ffe,
        0x3feff4bd4ec2b5d1, 0x3feff56c6601a694, 0x3feff610de0e3280, 0x3feff6ab5b7a56b2,
        0x3feff73c78ee0922, 0x3feff7c4c7bebbd5, 0x3feff844d07dfe7b, 0x3feff8bd137fbed7,
        0x3feff92e0958a16e, 0x3feff9982354e5fe, 0x3feff9fbcbe844a3, 0x3feffa5967172b46,
        0x3feffab152d9bce1, 0x3feffb03e778ef3b, 0x3feffb5177e61e55, 0x3feffb9a520d682b,
        0x3feffbdebf231ec7, 0x3feffc1f03ec9a2b, 0x3feffc5b6104afa8, 0x3feffc94131c100a,
        0x3feffcc95335ca8f, 0x3feffcfb56e02ed8, 0x3feffd2a506a44db,
    ]

    /// The byte of probability `p`: the count of boundaries at or below it (a
    /// binary search). A NaN has no byte and is the caller's to refuse.
    public static func byte(_ p: Double) -> UInt8 {
        var low = 0, high = boundaries.count
        while low < high {
            let middle = (low + high) / 2
            if boundaries[middle] <= p { low = middle + 1 } else { high = middle }
        }
        return UInt8(low)
    }
}
