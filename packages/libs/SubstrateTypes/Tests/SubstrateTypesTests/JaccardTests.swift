// JaccardTests.swift
//
// Cross-port Jaccard similarity and distance pins: edge cases and all
// 34 harness vectors with their ordered digest, mirrored in Rust jaccard/tests.rs.

import Testing
@testable import SubstrateTypes

struct JaccardTests {
    private func fp(_ b0: UInt64, _ b1: UInt64, _ b2: UInt64, _ b3: UInt64) -> Fingerprint256 {
        Fingerprint256(block0: b0, block1: b1, block2: b2, block3: b3)
    }

    // CRC-32/ISO-HDLC over 544 bytes in case-id order: similarity's eight
    // little-endian bytes, then distance's. Digest u32 0x1e94e82f is the
    // harness's LE-bytes hex "0x2fe8941e"; distance-first gives 0x2c3661cc.
    @Test("all 34 shared Jaccard vectors and their ordered CRC-32 digest")
    func sharedVectorDigest() {
        // Words and IEEE-754 bit patterns decode the harness's LE byte strings.
        let cases: [(Fingerprint256, Fingerprint256, UInt64, UInt64)] = [
            // case_000
            (fp(0xee0119c1bc4cf000, 0x88a35565e7fa2657, 0x03ad0b47bf74054c, 0xcab97088c3a956b7),
             fp(0x3dfea2be7df9a0ef, 0x0cf60cddd492097a, 0xcf1f41558f89e32a, 0xc1df95c571314e7f),
             0x3fd51de36942462c, 0x3fe5710e4b5edcea),
            // case_001
            (fp(0xdcd95323cba613c2, 0x5af7a3c9842a0e06, 0xd4c9574a1b005841, 0x29f100d743234df3),
             fp(0xdcd95323cba613c2, 0x5af7a3c9842a0e06, 0xd4c9574a1b005841, 0x29f100d743234df3),
             0x3ff0000000000000, 0x0000000000000000),
            // case_002
            (fp(0xc48c808e3087446f, 0x8aafae4a7a17304e, 0xe08881dd42446da5, 0x38277a6ccb7dcde9),
             fp(0x3b737f71cf78bb90, 0x755051b585e8cfb1, 0x1f777e22bdbb925a, 0xc7d8859334823216),
             0x0000000000000000, 0x3ff0000000000000),
            // case_003
            (fp(0x00ce3ba4f75f2869, 0xd9b8772e3b4eb7c8, 0xbafbf7d068d65345, 0xeb4a640c8095e0af),
             fp(0x00061ba0f3402821, 0x19103520294eb1c8, 0x0aebf15020060305, 0x624a640400850022),
             0x3fe2dd9ca81e9132, 0x3fda44c6afc2dd9c),
            // case_004
            (fp(0x9a6c75e58dae4223, 0xe743e3629a7d268e, 0x5bfff2fea1a54cc8, 0x59e71e592a470ddf),
             fp(0x8659bcd87316e298, 0x362cbd2f791683ed, 0x554f32fbc2802355, 0x5ba61920f10a3023),
             0x3fd4e5e0a72f0539, 0x3fe58d0fac687d64),
            // case_005
            (fp(0xb3c4520273711ff4, 0x98080479135eee2f, 0x739d5bb0b9605e87, 0xed03c2e0628a4f72),
             fp(0xb3c4520273711ff4, 0x98080479135eee2f, 0x739d5bb0b9605e87, 0xed03c2e0628a4f72),
             0x3ff0000000000000, 0x0000000000000000),
            // case_006
            (fp(0x6f9da2f2f5cc0d2e, 0xc5720023714ec37e, 0x598d0feee1ab6967, 0x40c5f0278f06241f),
             fp(0x90625d0d0a33f2d1, 0x3a8dffdc8eb13c81, 0xa672f0111e549698, 0xbf3a0fd870f9dbe0),
             0x0000000000000000, 0x3ff0000000000000),
            // case_007
            (fp(0x40b210bb67ef5bc3, 0x173ad6cde707df47, 0xbf17eccaf83bc50b, 0x8c55412b33a9d356),
             fp(0x00a0109003a95b43, 0x113a420ca304d041, 0x9805cc8a30128108, 0x0044010123a14146),
             0x3fe0ed7303b5cc0f, 0x3fde2519f89467e2),
            // case_008
            (fp(0xa572d53f5ef87697, 0xab44100e137b3825, 0xd1f9f4eac7cf8133, 0x5e00e87c9626b033),
             fp(0x1bfe0bfd0333c74f, 0xe4ad91dd98ed6fa1, 0x8f15f93fa186d83b, 0x25df23de1c183029),
             0x3fd5de8d81edfd6d, 0x3fe510b93f09014a),
            // case_009
            (fp(0xe01df3bb6c7799d7, 0xbceb82d78898c238, 0xfc9bc4bf87724ed2, 0x45e61f921c026cc0),
             fp(0xe01df3bb6c7799d7, 0xbceb82d78898c238, 0xfc9bc4bf87724ed2, 0x45e61f921c026cc0),
             0x3ff0000000000000, 0x0000000000000000),
            // case_010
            (fp(0x7f3d3cfa977c3112, 0xc218fffc8c6d0ecf, 0x0abff7029ef67846, 0x6dd029ebf45691f6),
             fp(0x80c2c3056883ceed, 0x3de700037392f130, 0xf54008fd610987b9, 0x922fd6140ba96e09),
             0x0000000000000000, 0x3ff0000000000000),
            // case_011
            (fp(0x31fb0b31a7673b71, 0xe7e3a535c95b05cd, 0xcfbbaa72d1f31d84, 0x3001168ef06dafc4),
             fp(0x20eb093026211021, 0x8502a13000100549, 0x81ba8250c0931c00, 0x10000288c0652d84),
             0x3fe0b7672a07a44c, 0x3fde9131abf0b768),
            // case_012
            (fp(0xd5f80d73bbfac5a3, 0x9d65276e3b7a54d7, 0x7207ed0bfd8121f5, 0xa8c0bd15e73e12ba),
             fp(0x8932120bf160fedb, 0xb811d3dfc86bd2c9, 0x8be114a86a178976, 0x15760dd98cccc224),
             0x3fd442e4fc240525, 0x3fe5de8d81edfd6e),
            // case_013
            (fp(0x775f17f540087da6, 0x5ac24e92c4c2e8a7, 0x040f0467425da40e, 0x9488b3e0f601ec0b),
             fp(0x775f17f540087da6, 0x5ac24e92c4c2e8a7, 0x040f0467425da40e, 0x9488b3e0f601ec0b),
             0x3ff0000000000000, 0x0000000000000000),
            // case_014
            (fp(0x3c6aab84b5ec5a69, 0x1454d44cbccf1f48, 0xd2462219f06715ed, 0x5ef399515d836ee0),
             fp(0xc395547b4a13a596, 0xebab2bb34330e0b7, 0x2db9dde60f98ea12, 0xa10c66aea27c911f),
             0x0000000000000000, 0x3ff0000000000000),
            // case_015
            (fp(0xc1ee7d1ffbc1963e, 0x7393e4e5990938fb, 0x95038ffd1b6b8c55, 0xc9fb2120a7b067ff),
             fp(0x80ea3c0f3a818402, 0x73010401990810c1, 0x940107a4136a0454, 0x49d02120021005c0),
             0x3fe12073615a240e, 0x3fddbf193d4bb7e4),
            // case_016
            (fp(0x3c12459b33eaef86, 0x12e8e80b3c82014b, 0x4da4653bb04ee633, 0x9668c5860163bc7e),
             fp(0xf05334ced4a2b1f2, 0xedf9a60f4645ad55, 0xda379c7e221e53c1, 0x83e8883841e48928),
             0x3fd4a245f202cc3e, 0x3fe5aedd06fe99e1),
            // case_017
            (fp(0x0c46f13d407a6b01, 0x9a315d7b7247149e, 0x6e2243438a92d81c, 0x2a45b7e36e0f9cc9),
             fp(0x0c46f13d407a6b01, 0x9a315d7b7247149e, 0x6e2243438a92d81c, 0x2a45b7e36e0f9cc9),
             0x3ff0000000000000, 0x0000000000000000),
            // case_018
            (fp(0x63c4e3d6074eb10a, 0x02f295a7cb187ba2, 0x035a0dba2e879324, 0x729460e59f6c8236),
             fp(0x9c3b1c29f8b14ef5, 0xfd0d6a5834e7845d, 0xfca5f245d1786cdb, 0x8d6b9f1a60937dc9),
             0x0000000000000000, 0x3ff0000000000000),
            // case_019
            (fp(0xf70f5c4691fa8c54, 0x584cd39928a5d491, 0x057e2eb00455a8b4, 0xcbbf566a43876c9e),
             fp(0xd606404481988410, 0x180cd29828a49411, 0x045a281000450000, 0x43a9006841834092),
             0x3fe1ce739ce739ce, 0x3fdc6318c6318c64),
            // case_020
            (fp(0x638a267953a16215, 0xa1d901eca5ce0629, 0x9588dc31ab0aad91, 0x85a3d2277cecf629),
             fp(0x651060752b17a5f3, 0x51684692aaf8352b, 0x0a3d37da97439aed, 0xcf48f7ae014365a1),
             0x3fd29fd4a7f529fd, 0x3fe6b015ac056b02),
            // case_021
            (fp(0xac6145d309350a14, 0x084dc611ba5fe621, 0xd0e5472a8333232e, 0xf0fd426ef5c0d982),
             fp(0xac6145d309350a14, 0x084dc611ba5fe621, 0xd0e5472a8333232e, 0xf0fd426ef5c0d982),
             0x3ff0000000000000, 0x0000000000000000),
            // case_022
            (fp(0xa692dc2d83f9448b, 0x00f49caf920934fa, 0x90f75f5a49a7fafd, 0x2d0ede15986f6dd8),
             fp(0x596d23d27c06bb74, 0xff0b63506df6cb05, 0x6f08a0a5b6580502, 0xd2f121ea67909227),
             0x0000000000000000, 0x3ff0000000000000),
            // case_023
            (fp(0x26bfdc08244de4d4, 0x87d19c06a6878a4d, 0xf1083c5b23fc5d30, 0xd0785f892fd056f6),
             fp(0x041f400000440404, 0x830090008686084c, 0x6000285820781c20, 0x00380e012dd00230),
             0x3fde739ce739ce74, 0x3fe0c6318c6318c6),
            // case_024
            (fp(0x73d510a19f62613e, 0xbf8c02339c4e5713, 0x3406faf8f0035384, 0xaf6bd7dc306bb2b5),
             fp(0x22d6a562b688e22f, 0x05b150328254b2d1, 0xff942df1558aa241, 0xcb5d67b3913bbe49),
             0x3fd74de9bd37a6f5, 0x3fe4590b21642c86),
            // case_025
            (fp(0x5d8659307f1bac49, 0x4d4cb151cc62be78, 0xc2841d6558c0868e, 0xa78da07883f08060),
             fp(0x5d8659307f1bac49, 0x4d4cb151cc62be78, 0xc2841d6558c0868e, 0xa78da07883f08060),
             0x3ff0000000000000, 0x0000000000000000),
            // case_026
            (fp(0x5b22454738aacb1f, 0x8af21736b92598e4, 0x7bed8bad9ef851b5, 0x4071bd5362d86a64),
             fp(0xa4ddbab8c75534e0, 0x750de8c946da671b, 0x841274526107ae4a, 0xbf8e42ac9d27959b),
             0x0000000000000000, 0x3ff0000000000000),
            // case_027
            (fp(0xa83422d416aab720, 0x0666f0b43f091451, 0xb474f4ba66045c4f, 0x0ee83651f0e6d6a8),
             fp(0x8830204414a2b100, 0x0640801404011050, 0x004450aa66045843, 0x0a082440d0a4c488),
             0x3fe1611a7b9611a8, 0x3fdd3dcb08d3dcb0),
            // case_028
            (fp(0x634461eb7020ea96, 0x739e6a23246a7f2c, 0x6d410adefcf79cf8, 0xd6ef724803039e96),
             fp(0x1dd4228de487c5d6, 0x735a729060d8d602, 0x93868935c88cd968, 0x13c2823f8b789868),
             0x3fd4fbcda3ac10c9, 0x3fe582192e29f79c),
            // case_029
            (fp(0x6f3edae7bed8414a, 0x3aeb867751861925, 0x5ebcd07ab4f325a8, 0x9f2f8801da014057),
             fp(0x6f3edae7bed8414a, 0x3aeb867751861925, 0x5ebcd07ab4f325a8, 0x9f2f8801da014057),
             0x3ff0000000000000, 0x0000000000000000),
            // case_030
            (fp(0x8aa8d0d1ceb43943, 0xcf815955ff71ff78, 0x6d96b0c0ae3207fe, 0x8cd336feb2239068),
             fp(0x75572f2e314bc6bc, 0x307ea6aa008e0087, 0x92694f3f51cdf801, 0x732cc9014ddc6f97),
             0x0000000000000000, 0x3ff0000000000000),
            // case_031
            (fp(0x76618e9dc17a3841, 0xab975301b9d7fa83, 0x32ab28c9b8312a6c, 0x00405fe489f4f6e6),
             fp(0x62410a0000100800, 0x828100003017e000, 0x0280004020112040, 0x0040566481207064),
             0x3fd8748d8748d875, 0x3fe3c5b93c5b93c6),
            // case_032
            (fp(0x0000000000000000, 0x0000000000000000, 0x0000000000000000, 0x0000000000000000),
             fp(0x0000000000000000, 0x0000000000000000, 0x0000000000000000, 0x0000000000000000),
             0x0000000000000000, 0x3ff0000000000000),
            // case_033
            (fp(0x0000000000000000, 0x0000000000000000, 0x0000000000000000, 0x0000000000000000),
             fp(0x55a4f3e8abda896a, 0xa0945aaa4460107a, 0x11f5bd34b490305a, 0x8b097559b5291ff1),
             0x0000000000000000, 0x3ff0000000000000),
        ]
        #expect(cases.count == 34)
        var forward: [UInt8] = []
        var reverse: [UInt8] = []
        for (index, vector) in cases.enumerated() {
            let (a, b, expectedSimilarity, expectedDistance) = vector
            let similarity = Jaccard.similarity(a, b).bitPattern
            let distance = Jaccard.distance(a, b).bitPattern
            #expect(similarity == expectedSimilarity, "case \(index) similarity")
            #expect(distance == expectedDistance, "case \(index) distance")
            let similarityBytes = (0..<8).map { UInt8(truncatingIfNeeded: similarity >> ($0 * 8)) }
            let distanceBytes = (0..<8).map { UInt8(truncatingIfNeeded: distance >> ($0 * 8)) }
            forward += similarityBytes + distanceBytes
            reverse += distanceBytes + similarityBytes
        }
        #expect(forward.count == 544)
        let digest = crc32(forward)
        #expect(digest == 0x1e94e82f)
        let littleEndianHex = "0x" + (0..<4).map {
            let byte = UInt8(truncatingIfNeeded: digest >> ($0 * 8))
            let hex = String(byte, radix: 16)
            return hex.count == 1 ? "0" + hex : hex
        }.joined()
        #expect(littleEndianHex == "0x2fe8941e")
        let reverseDigest = crc32(reverse)
        #expect(reverseDigest == 0x2c3661cc)
        #expect(reverseDigest != digest)
    }

    private func crc32(_ bytes: [UInt8]) -> UInt32 {
        // Reflected ISO-HDLC polynomial, with all-ones init and xorout.
        var crc: UInt32 = 0xffffffff
        for byte in bytes {
            crc ^= UInt32(byte)
            for _ in 0..<8 {
                crc = crc & 1 == 0 ? crc >> 1 : (crc >> 1) ^ 0xedb88320
            }
        }
        return crc ^ 0xffffffff
    }

    @Test("golden pins: identity, disjoint, empty-union, thirds")
    func pins() {
        let a = fp(0b1011, 0, 0, .max)
        #expect(Jaccard.similarity(a, a) == 1.0)
        #expect(Jaccard.similarity(fp(0b1011, 0, 0, 0), fp(0b0100, 0, 1, 0)) == 0.0)
        #expect(Jaccard.similarity(fp(0, 0, 0, 0), fp(0, 0, 0, 0)) == 0.0)
        let x = fp(0b011, 0, 0, 0)
        let y = fp(0b110, 0, 0, 0)
        #expect(Jaccard.similarity(x, y) == 1.0 / 3.0)
        #expect(Jaccard.distance(x, y) == 1.0 - 1.0 / 3.0)
    }
}
