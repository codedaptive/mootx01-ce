// SHA256SweepTests.swift
//
// Characterisation tests that pin the output of `SHA256.hash(_ bytes: [UInt8])`
// (SHA256.swift). Every digest here must stay byte-identical under any rewrite of
// that function, whether for speed or otherwise: a mismatch means the output
// changed, and every audit content ID built on it changes with it.
//
// Three groups:
//   1. Length sweep: every length 0...200 of `sweepInput`. Covers the empty
//      message, the single-block range and the padding boundaries.
//   2. Large input: one 3_890_000-byte message of many blocks, ending mid-block.
//   3. Debug bench: env-gated wall-clock timing of the same hash. It asserts
//      digests only, never timings, and runs only when SK_SHA_BENCH=1.
//
// Every digest here was computed by Python's hashlib (`python3 -I -c`) over the
// bytes `sweepInput` produces. None was derived from SHA256.swift.

import Foundation  // ProcessInfo and String(format:); the Foundation overlay is required on non-Darwin
import Testing
@testable import SubstrateKernel

// MARK: - Shared input and pinned digests

/// The sweep input of length `n`: byte `i` is `UInt8(i % 251)`.
///
/// 251 is prime and does not divide 64, so the first byte of each 64-byte block
/// differs from the first byte of the next block. The values run 0...250, so the
/// bytes 251...255 never occur in this input.
private func sweepInput(_ n: Int) -> [UInt8] {
    // A plain loop into a preallocated buffer, not `map` over a range. In a Debug build
    // the closure-based form costs far more per byte, and the 3_890_000-byte input is
    // built inside the large-input test on every run.
    var bytes = [UInt8](repeating: 0, count: n)
    bytes.withUnsafeMutableBufferPointer { buffer in
        var i = 0
        while i < n {
            buffer[i] = UInt8(i % 251)
            i += 1
        }
    }
    return bytes
}

/// Lowercase hex encoding of a digest, for comparison with the pinned strings.
private func sweepHex(_ bytes: [UInt8]) -> String {
    bytes.map { String(format: "%02x", $0) }.joined()
}

/// Length of the large input in bytes. 3_890_000 mod 64 is 16, so the message ends 16 bytes
/// into its final block, and the padding fits in that same block (a one-block padded tail).
private let largeInputLength = 3_890_000

/// Pinned SHA-256 digest (lowercase hex) of `sweepInput(largeInputLength)`.
private let largeInputDigestHex = "1e92241046278e732d3bf773da474f41a16892f634329df1c74869937da5a482"

/// Pinned SHA-256 digests (lowercase hex) of `sweepInput(n)`, indexed by `n` for n in
/// 0...200. The comment on each line gives its `n`. Computed by Python hashlib.
private let sweepDigestsHex: [String] = [
    "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", // n=0
    "6e340b9cffb37a989ca544e6bb780a2c78901d3fb33738768511a30617afa01d", // n=1
    "b413f47d13ee2fe6c845b2ee141af81de858df4ec549a58b7970bb96645bc8d2", // n=2
    "ae4b3280e56e2faf83f414a6e3dabe9d5fbe18976544c05fed121accb85b53fc", // n=3
    "054edec1d0211f624fed0cbca9d4f9400b0e491c43742af2c5b0abebf0c990d8", // n=4
    "08bb5e5d6eaac1049ede0893d30ed022b1a4d9b5b48db414871f51c9cb35283d", // n=5
    "17e88db187afd62c16e5debf3e6527cd006bc012bc90b51a810cd80c2d511f43", // n=6
    "57355ac3303c148f11aef7cb179456b9232cde33a818dfda2c2fcb9325749a6b", // n=7
    "8a851ff82ee7048ad09ec3847f1ddf44944104d2cbd17ef4e3db22c6785a0d45", // n=8
    "f8348e0b1df00833cbbbd08f07abdecc10c0efb78829d7828c62a7f36d0cc549", // n=9
    "1f825aa2f0020ef7cf91dfa30da4668d791c5d4824fc8e41354b89ec05795ab3", // n=10
    "78a6273103d17c39a0b6126e226cec70e33337f4bc6a38067401b54a33e78ead", // n=11
    "fff3a9bcdd37363d703c1c4f9512533686157868f0d4f16a0f02d0f1da24f9a2", // n=12
    "86eba947d50c2c01570fe1bb5ca552958dabbdbb59b0657f0f26e21ff011e5c7", // n=13
    "ab107f1bd632d3c3f5c724a99d024f7faa033f33c07696384b604bfe78ac352d", // n=14
    "7071fc3188fde7e7e500d4768f1784bede1a22e991648dcab9dc3219acff1d4c", // n=15
    "be45cb2605bf36bebde684841a28f0fd43c69850a3dce5fedba69928ee3a8991", // n=16
    "3e5718fea51a8f3f5baca61c77afab473c1810f8b9db330273b4011ce92c787e", // n=17
    "7a096cc12702bcfa647ee070d4f3ba4c2d1d715b484b55b825d0edba6545803b", // n=18
    "5f9a753613d87b8a17302373c4aee56faa310d3b24b6ae1862d673aa22e1790f", // n=19
    "e7aebf577f60412f0312d442c70a1fa6148c090bf5bab404caec29482ae779e8", // n=20
    "75aee9dcc9fbe7ddc9394f5bc5d38d9f5ad361f0520f7ceab59616e38f5950b5", // n=21
    "22cb4df00cddd6067ad5cfa2bba9857f21a06843e1a6e39ad1a68cb9a45ab8b7", // n=22
    "f6a954a68555187d88cd9a026940d15ab2a7e24c7517d21ceeb028e93c96f318", // n=23
    "1d64add2a6388367c9bc2d1f1b384b069a6ef382cdaaa89771dd103e28613a25", // n=24
    "b729ce724d9a48d3884dbfcbee1d3793d922b29fa9d639e7290af4978263772b", // n=25
    "b858da80d8a57dc546905fd147612ebddd3c9188620405d058f9ee5ab1e6bc52", // n=26
    "d78750726155a89c9131d0ecf2704b973b8710865bf9e831845de4f2dcbc19da", // n=27
    "dc27f8e8ee2d08a2bccbb2dbd6c8e07ffba194101fc3458c34ded55f72c0971a", // n=28
    "d09bea65dff48928a14b79741de3274b646f55ac898b71a66fa3eae2d9facd77", // n=29
    "f2192584b67da35dfc26f743e5f53bb0376046f899dc6dabd5e7b541ae86c32f", // n=30
    "4f23c2ca8c5c962e50cd31e221bfb6d0adca19111dca8e0c62598ff146dd19c4", // n=31
    "630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd", // n=32
    "5d8fcfefa9aeeb711fb8ed1e4b7d5c8a9bafa46e8e76e68aa18adce5a10df6ab", // n=33
    "14cdbf171499f86bd18b262243d669067efbdbb5431a48289cf02f2b5448b3d4", // n=34
    "f12dd12340cb84e4d0d9958d62be7c59bb8f7243a7420fd043177ac542a26aaa", // n=35
    "5d7e2d9b1dcbc85e7c890036a2cf2f9fe7b66554f2df08cec6aa9c0a25c99c21", // n=36
    "f4d285f47a1e4959a445ea6528e5df3efab041fa15aad94db1e2600b3f395518", // n=37
    "a2fd0e15d72c9d18f383e40016f9ddc706673c54252084285aaa47a812552577", // n=38
    "4aba23aea5e2a91b7807cf3026cdd10a1c38533ce55332683d4ccb88456e0703", // n=39
    "5faa4eec3611556812c2d74b437c8c49add3f910f10063d801441f7d75cd5e3b", // n=40
    "753629a6117f5a25d338dff10f4dd3d07e63eecc2eaf8eabe773f6399706fe67", // n=41
    "40a1ed73b46030c8d7e88682078c5ab1ae5a2e524e066e8c8743c484de0e21e5", // n=42
    "c033843682818c475e187d260d5e2edf0469862dfa3bb0c116f6816a29edbf60", // n=43
    "17619ec4250ef65f083e2314ef30af796b6f1198d0fddfbb0f272930bf9bb991", // n=44
    "a8e960c769a9508d098451e3d74dd5a2ac6c861eb0341ae94e9fc273597278c9", // n=45
    "8ebfeb2e3a159e9f39ad7cc040e6678dade70d4f59a67d529fa76af301ab2946", // n=46
    "ef8a7781a95c32fa02ebf511eda3dc6e273be59cb0f9e20a4f84d54f41427791", // n=47
    "4dbdc2b2b62cb00749785bc84202236dbc3777d74660611b8e58812f0cfde6c3", // n=48
    "7509fe148e2c426ed16c990f22fe8116905c82c561756e723f63223ace0e147e", // n=49
    "a622e13829e488422ee72a5fc92cb11d25c3d0f185a1384b8138df5074c983bf", // n=50
    "3309847cee454b4f99dcfe8fdc5511a7ba168ce0b6e5684ef73f9030d009b8b5", // n=51
    "c4c6540a15fc140a784056fe6d9e13566fb614ecb2d9ac0331e264c386442acd", // n=52
    "90962cc12ae9cdae32d7c33c4b93194b11fac835942ee41b98770c6141c66795", // n=53
    "675f28acc0b90a72d1c3a570fe83ac565555db358cf01826dc8eefb2bf7ca0f3", // n=54
    "463eb28e72f82e0a96c0a4cc53690c571281131f672aa229e0d45ae59b598b59", // n=55
    "da2ae4d6b36748f2a318f23e7ab1dfdf45acdc9d049bd80e59de82a60895f562", // n=56
    "2fe741af801cc238602ac0ec6a7b0c3a8a87c7fc7d7f02a3fe03d1c12eac4d8f", // n=57
    "e03b18640c635b338a92b82cce4ff072f9f1aba9ac5261ee1340f592f35c0499", // n=58
    "bd2de8f5dd15c73f68dfd26a614080c2e323b2b51b1b5ed9d7933e535d223bda", // n=59
    "0ddde28e40838ef6f9853e887f597d6adb5f40eb35d5763c52e1e64d8ba3bfff", // n=60
    "4b5c2783c91ceccb7c839213bcbb6a902d7fe8c2ec866877a51f433ea17f3e85", // n=61
    "c89da82cbcd76ddf220e4e9091019b9866ffda72bee30de1effe6c99701a2221", // n=62
    "29af2686fd53374a36b0846694cc342177e428d1647515f078784d69cdb9e488", // n=63
    "fdeab9acf3710362bd2658cdc9a29e8f9c757fcf9811603a8c447cd1d9151108", // n=64
    "4bfd2c8b6f1eec7a2afeb48b934ee4b2694182027e6d0fc075074f2fabb31781", // n=65
    "b6dfd259f6e0d07deb658a88148f8253f9bbbb74ddd6db3edbe159a56bc35073", // n=66
    "8fa5913b62847d42bb4b464e00a72c612d2ab0df2af0b9a96af8d323fa509077", // n=67
    "7ded979c0153ebb9ef28a15a314d0b27b41c4f8eed700b54974b48eb3ecaf91c", // n=68
    "1cf3aa651dcf35dbfe296e770ad7ebc4e00bcccd0224db296183dc952d0008c9", // n=69
    "5767d69a906d4860db9079eb7e90ab4a543e5cb032fce846554aef6ceb600e1d", // n=70
    "8189e3d54767d51e8d1942659a9e2905f9ec3ae72860c16a66e75b8cc9bd2087", // n=71
    "107de2bc788e11029f7851f8e1b0b5afb4e34379c709fc840689ebd3d1f51b5b", // n=72
    "169f6f093a9be82febe1a6a4471425697ec25d5040b472c5b1822aeea2625988", // n=73
    "2087ebd358ae3ea2a092fc19c2dfee57c5f0860296bc7b057c14e1227c5cb9d1", // n=74
    "182ab56f7739e43cee0b9ba1e92c4b2a81b088705516a5243910159744f21be9", // n=75
    "081f6c68899a48a1be455a55416104921d2fe4bdae696f4b72f9d9626a47915e", // n=76
    "5ce02376cc256861b78f87e34783814ba1aec6d09ab500d579ed8ee95c8afcc8", // n=77
    "b93e407404e3e95f20fd647365e0e7f46afabe9af1ff083af996135e00d54009", // n=78
    "e81fa832b37be8ed8f79da29987aa4d61310dcb14b2859dedf8fb1daa2541fd3", // n=79
    "c56705fea5b110b8dc63688533ced21167e628017387c885423b835a55edd5ef", // n=80
    "c2226285d08a245a17058ed2d24ad095b714f608ae364fddf119e0a7df890540", // n=81
    "f9c270da8793221a6809ac685fdd4f5387e0fe1ee6aaf01c74f1e0a719621614", // n=82
    "e69befd6ef7f685c36e343ac1702d87ad6a0e4ac8c0d5c521d04aad4ef0b7458", // n=83
    "4e3033562ad74a7d43eb5ff5fc2382622c6307cb10e245ad62da77c4c63cb178", // n=84
    "2ea17629472564a59e5eb845a2cdd04f442df2ff26bcc866e400f77158d612a1", // n=85
    "b90223df74dd49a8a1461f340f2d7a90f96903ccbb5bc3c74ea3658fc8948b20", // n=86
    "e0209f42b927ec9c0f6d6a76007ed540e9bdd6e427b3368a1ea6c5e7565972dd", // n=87
    "10d9bd424114319c0999adf6288f74060cd8918ef1228827a6269b2bf0f0880c", // n=88
    "7d1978a65ac94dbbcdc62e3d81850299fe157dd9b7bd9e01b170156210d2815a", // n=89
    "e052dff9e1c94aaa49556f86fad55029a4875839fda57f5005f4c4403876b256", // n=90
    "58d29459b2130a2e151252d408b95e6dac424c564062eb911cc76440cb926ca0", // n=91
    "4e4530c392316f598e1bd07f32166380a8f712a33a48e9eb4247131ec5dc05d3", // n=92
    "a09c9d3e42342c7dea44edb4aeb48cf6727cacd8032a12cf77a25829fc249d32", // n=93
    "eb978d0f1ac03ce5c3510b5f4a16073a7a2bdc15c4ab7777dcf01030cc316667", // n=94
    "7d1905a3ace827ea1ac51c4fa08c281ed3be87e7f4e928d696bfde35c8f2dc0f", // n=95
    "08359b108fa567f5dcf319fa3434da6abbc1d595f426372666447f09cc5a87dc", // n=96
    "a7b3830ffab0f2bbabbef6df0b169a7917008bf238880bbf8c20b8e000077312", // n=97
    "b4f5d9b1555994c5ebaebd82918d560a3bf82962a171a1614e7551939e943366", // n=98
    "014ecaea1b378900f1212898c6ddb01565d81af1d0ef78df5e28d46e9caf7cfc", // n=99
    "bce0aff19cf5aa6a7469a30d61d04e4376e4bbf6381052ee9e7f33925c954d52", // n=100
    "4565d7b898ccea3139ad260f9273115f806b30079d7683218c4e3ecd43af3b33", // n=101
    "ddadeb660fe8902c9fb2db9b6cf237c9ce5b31753398085c4367eb5910b9cc13", // n=102
    "c15a8928131f6687dd10f3c115ddf8d7c8f2df7e18d12c08c4fd16f666ce60ba", // n=103
    "ae8e3d799b1353a39815f90eceebefa265cc448fe39faf2008cb20784cb2df9f", // n=104
    "98545371a3d9981abe5ab4a32a1d7b2fadd9801d89da52a94a4f78a42740d21c", // n=105
    "6323dce2f8b3a04dcea8d205602348c40403cb200c677eb1a1c0fe37edb6eb2f", // n=106
    "8150f7c5da910d709ff02ddf85dd293c6a2672633de8cda30f2e0aa58b14b0c4", // n=107
    "44d21db70716bd7644cb0d819fa6791805ebc526ea32996a60e41dc753fcfafc", // n=108
    "b9b7c375cca45db19466ebd0fe7c9e147948cc42c1c90f0579728cfb2651956d", // n=109
    "a47a551b01e55aaaa015531a4fa26a666f1ebd4ba4573898de712b8b5e0ca7e9", // n=110
    "60780e9451bdc43cf4530ffc95cbb0c4eb24dae2c39f55f334d679e076c08065", // n=111
    "09373f127d34e61dbbaa8bc4499c87074f2ddb10e1b465f506d7d70a15011979", // n=112
    "13aaa9b5fb739cdb0e2af99d9ac0a409390adc4d1cb9b41f1ef94f8552060e92", // n=113
    "5b0a32f1219524f5d72b00ba1a1b1c09a05ff10c83bb7a86042e42988f2afc06", // n=114
    "32796a0a246ea67eb785eda2e045192b9d6e40b9fe2047b21ef0cee929039651", // n=115
    "da9ab8930992a9f65eccec4c310882cab428a708e6c899181046a8c73af00855", // n=116
    "9c94557382c966753c8cab0957eaedbe1d737b5fcb35c56c220ddd36f8a2d351", // n=117
    "d32ab00929cb935b79d44e74c5a745db460ff794dea3b79be40c1cc5cf5388ef", // n=118
    "da18797ed7c3a777f0847f429724a2d8cd5138e6ed2895c3fa1a6d39d18f7ec6", // n=119
    "f52b23db1fbb6ded89ef42a23ce0c8922c45f25c50b568a93bf1c075420bbb7c", // n=120
    "335a461692b30bba1d647cc71604e88e676c90e4c22455d0b8c83f4bd7c8ac9b", // n=121
    "3d08c4d7bdda7ec922b0741df357de46e7bd102f9ab7a5c67624ab58da6d9d75", // n=122
    "cc63be92e3a900cd067da89473b61b40579b54ef54f8305c2ffcc893743792e9", // n=123
    "865447fc4fae01471f2fc973bfb448de00217521ef02e3214d5177ea89c3ef31", // n=124
    "3daa582f9563601e290f3cd6d304bff7e25a9ee42a34ffbac5cf2bf40134e0d4", // n=125
    "5dda7cb7c2282a55676f8ad5c448092f4a9ebd65338b07ed224fcd7b6c73f5ef", // n=126
    "92ca0fa6651ee2f97b884b7246a562fa71250fedefe5ebf270d31c546bfea976", // n=127
    "471fb943aa23c511f6f72f8d1652d9c880cfa392ad80503120547703e56a2be5", // n=128
    "5099c6a56203f9687f7d33f4bfdf576d31dc91f6b695ecea38b2770c87631135", // n=129
    "8d39b60b9c767c58975b270c1d6b13c9b4507e5aee7ad496a3528e4c7f880721", // n=130
    "3acc128faf01077789746edcfd1051d90bc1591342402d9b3cdd06d7315702a4", // n=131
    "ce1662d4c8b1f54d322593ee8ab385763e51dea92c9b4d56bc0e2f85111f0438", // n=132
    "aacb65e7c9055b105cf02c47024cdf79a58229132e66ca0ddf0d74ef6a3fd5c8", // n=133
    "478ab134487ede9921619f1eebac30646919d6ab7146c6928c44732ccc897929", // n=134
    "6a053848cfe83c0fc8c8a81dd84f6b946c63193cd25cdd5dad45f08be8019e89", // n=135
    "ffc555203945df4e81d75f316e4c25fdc0bc4e96412f4f469349eb716f001a7d", // n=136
    "81d45be06329d63a2d8a8599d445676933bea1678fc586795b4ecbb838d4d158", // n=137
    "d08809a9e5b00fc9266b3813679f40acd6c2596d3de4f28f4d20d98c440aa483", // n=138
    "e1796a03c9ed287ef757eee771d116e4dfd8c416f6b5a9e592c1f0e81c0deaa1", // n=139
    "b4a4e5d6560fa3e9629064546ac97f14cd4d023c097ccbf06838ccef4fdcd8f1", // n=140
    "9b293d748d30240d3ddc496b722fc92d57f665271b060e82410d8de18970dc1d", // n=141
    "ef145232e5b19630e0b389891f688161d047c269c7cf22dbff114514572f5813", // n=142
    "985f19128703afeee38d22797c0cae5f450cc290a6a5b9253dd908420e9032ff", // n=143
    "66f952a83339274eb287b64ef7b028d88915ac6df06a183f7c0436fa2b25107b", // n=144
    "46af22be1b576de71971c25e88c18a3295f0ac762a412a11105cef20fa2f5840", // n=145
    "e81901f41344683448a03db259d1071c9b2f91001781ae34a0b39a0988381fc2", // n=146
    "a5c602c1401ad5029efffaf188f27f9b96b441631a77448551ee337b9dc0e7e8", // n=147
    "8317b3fb2181158cfdccfaeb8f8a1736961476717801ae9de7c9a59dc395ef1c", // n=148
    "7834d0515667e46923f3a6c054268e06bc2301491b8eda225d1f4317918206fe", // n=149
    "f22b2e614e92d6453612b707385038300293d2cc292b148bc5335754b5ea30fd", // n=150
    "1d683f2a7c58ac74fab45761235c3e9682f1329b6d96e260a7c67d2d58b233b6", // n=151
    "f584eff8c5152fb6b2699806508cdb7148138ecb6dd564b02bfc021fd0ec586a", // n=152
    "afa8661046fa83e7c261167f35f6379c00d3a3a9ca46c48fb0bad2c49dda7933", // n=153
    "9fedc8a3aa430d6d911b714a151e5f17a4acf52f4239617eec7c9b9d7775612b", // n=154
    "8de202b9c283c236da5d2cd5e556de9c1822c19dab36e09f690cf70d3c963e97", // n=155
    "31b96fecbf0c2839a29c4acd7098c2701cab152d424e266cf07a16875604365e", // n=156
    "3f1a0f65ee12f7efe64477247359af8ef02cf27d104481b4f5922f71432b8178", // n=157
    "f4c34f764e0a9e37c080d28f01c4bbe24dad0cc65a88b1fa6b28802a4b799865", // n=158
    "85ac7f3761f77772e28c3a9b658aa0e04d9dd3a6bc365c30324948b0ede18b88", // n=159
    "448ebbc9e1a31220a2f3830c18eef61b9bd070e5084b7fa2a359fe729184c719", // n=160
    "97f5eac07cdc76f1f0faa10b0081cfaff3fab72095680a4516c723fde98916de", // n=161
    "6b572b21caa06fc6a1bdab77da3bc07377919088ee96603628354c0b3800661d", // n=162
    "27fcdcc7e2ee00f1dcb07aac445a436ab5dee2c14b04621acd387ec50e8efa50", // n=163
    "e839cfc21e8e77997e643efa04f7150e6cc68864cbea745aefaf47a9363df709", // n=164
    "ba6bad069acc2d0bedf36e2b6cc005d31eb76b0da9de46e09209ff004ae25200", // n=165
    "7d3e6ad6d9017d79d15eb518ebbac828d64449c39f0942ee6e7798479e7615a4", // n=166
    "697c581d18edb2692249fc07aae307d3cc263033cb32f16ef3c0b57429695a43", // n=167
    "7f7193dd3c6c273cdd66488f8aa5dbe3542a22bf0fcda7d6fb93235178c4589e", // n=168
    "6e944d621f9e13bc22d4ae68aaa8cb15605ed9680acd7f16e5b0f94149b634cd", // n=169
    "491602f722b2a6ef3976a696e286d99e19259d3a4ffb957d18a7128a6fb37a8c", // n=170
    "f2b51a1a5c12e9b07f152812895f2ab51a9727021e389555a58507ea7ff16e51", // n=171
    "dfabc97f215403a3cc2bcf132a35fc832e87b7de0f2e7560f2ad9d8f06e38b63", // n=172
    "73b1f1000c7677ebdcef2a2a25e27b06d9c163209add77a16f0e2b70e56d5c52", // n=173
    "21803c877b81b590015dab430568cf4d7c0247eea6147a18ac4fc3492996cb79", // n=174
    "b7e3c3ea326a5fd558d70efe2bc6469732a2894dfdeca106093611a4a8d4b025", // n=175
    "5ae91d2295e6706191b760661d48e365441de12340006130c42c7b38faa48393", // n=176
    "efe3f35371f700217362155403d2b3f912b751d69d6bf80a59a86d4911718651", // n=177
    "af37eee16b62d9665944da23a7712f454640ceeb958f20fd33fdd1ee515dabd9", // n=178
    "2537ac29dc1561ee49a0bc1aadb863c435a669d18d5e7e890ed3e11a014ce411", // n=179
    "e360918d85b02d655ea572d081c83b019691e8665908d6a6fbf9d5673a13d892", // n=180
    "37e7218560603527cc8db9a5a1da89fa27df1da7dd9c54c0c7a2405d8a5208a1", // n=181
    "621009f0bf8ca1d70eedfa30eb6e2979794469b4e99ee385fd9501712b45cb6a", // n=182
    "b1459345163aed1c356302a5230f8912564b04f340610b18ef1aa2c47b418981", // n=183
    "82f63a1d007fd9796756abbbf51c246884dde3d79cf9cacacc901462ae75e3ff", // n=184
    "78d8ce1ccd46cf92fb4e255f183bc9f355e5e494b3180c0da9154e17a1d61f74", // n=185
    "8882ee8501069ba507a3a5f309e8e3f9dcfb13987ec293c60feba4f1fabc5ba7", // n=186
    "c62efddbd622094486c1ededca74ad47c8ce4c7661d9f58c2723403bb42b45b6", // n=187
    "93301c8548f3afc25d7e157eaf7c8dbf5edb029bd829136600593067cd4b0c5c", // n=188
    "19961686c66d9e10e2ce38a14652121e533d5f04bbeea193210cb0a7b88396f3", // n=189
    "b454dbe07fb100ea743cd193ea1953a9e6d62a07fde0f3325c362e4f3d7b694f", // n=190
    "d280f473c251cb75c91880ea0eca2a2f1cda3152bef54a38c4a3aedad615c819", // n=191
    "8b4a544837a1a0280fa8a7c82865c27a1064b3cc6281fda0753566b9bb104a87", // n=192
    "7daafa7aed7d63d06a98b7b6f785eab5427d084f30d5c9ee6dd0d2f3ada329e6", // n=193
    "dc0b1c61c4001cfe707c52875e026e4eefbafc09ab767f8f3ac55e9c78406e4a", // n=194
    "cd855c9ecb3cd846efd1111aeb02c8563f7aef9988ac4c597fab35b4235604c5", // n=195
    "28ece33729cdeff79a863cdfa359b51cebe29f8a947954306338c11a89866e62", // n=196
    "59a6aed6a44d5a52565289ccc377966b6a1ab41ac339e72475f49bb136befa91", // n=197
    "3458d07857503fcadabbc5dfc7b905bc373b77cb058d87feb35443a0aa7ce204", // n=198
    "76ccea5a51d93c238bd3a745ff8acd3c848a15c85d12e3d5c9743ecc094773a4", // n=199
    "1901da1c9f699b48f6b2636e65cbf73abf99d0441ef67f5c540a42f7051dec6f", // n=200
]

// MARK: - Length sweep

/// Length sweep: `SHA256.hash` over `sweepInput(n)` for every n in 0...200.
///
/// The lengths 55 and 56, 119 and 120, and 183 and 184 straddle the point where the
/// padding no longer fits in the last block: the 0x80 marker plus the 8-byte length
/// fit only while the length mod 64 is at most 55.
@Suite("SHA256 length sweep")
struct SHA256LengthSweepTests {

    /// Every length 0...200 hashes to its pinned digest. A mismatch names its `n` and
    /// both digests in the failure message.
    @Test("every length 0...200 matches its pinned digest")
    func everyLengthMatchesPinnedDigest() throws {
        try #require(sweepDigestsHex.count == 201, "the table must hold one digest per length 0...200")
        for n in 0...200 {
            let input = sweepInput(n)
            #expect(input.count == n, "sweepInput(\(n)) must have \(n) bytes")
            let actual = sweepHex(SHA256.hash(input))
            #expect(actual == sweepDigestsHex[n], "n=\(n): got \(actual), pinned \(sweepDigestsHex[n])")
        }
    }
}

// MARK: - Large input

/// Large input: one message of `largeInputLength` bytes, many blocks, ending mid-block.
@Suite("SHA256 large input")
struct SHA256LargeInputTests {

    /// The 3_890_000-byte input hashes to its pinned digest.
    @Test("3_890_000-byte input matches its pinned digest")
    func largeInputMatchesPinnedDigest() {
        let input = sweepInput(largeInputLength)
        #expect(input.count == largeInputLength)
        #expect(sweepHex(SHA256.hash(input)) == largeInputDigestHex)
    }
}

// MARK: - Debug bench

/// Duration as milliseconds, as a Double.
private func millisecondsOf(_ duration: Duration) -> Double {
    // `components` is (seconds, attoseconds). One millisecond is 10^15 attoseconds.
    Double(duration.components.seconds) * 1_000
        + Double(duration.components.attoseconds) / 1e15
}

/// Median, minimum and maximum of a non-empty set of timings, in milliseconds.
private struct BenchSummary {
    let medianMs: Double
    let minMs: Double
    let maxMs: Double

    /// Summarises `samplesMs`. The median of an even count is the mean of the two middle samples.
    init(samplesMs: [Double]) {
        precondition(!samplesMs.isEmpty, "a bench summary needs at least one sample")
        let sorted = samplesMs.sorted()
        let mid = sorted.count / 2
        medianMs = sorted.count % 2 == 1 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2
        minMs = sorted[0]
        maxMs = sorted[sorted.count - 1]
    }
}

/// Formats a timing or rate with three decimals for the `SK_SHA_BENCH` lines.
private func benchFormat(_ value: Double) -> String {
    String(format: "%.3f", value)
}

/// Debug bench: wall-clock timing of `SHA256.hash` on the 3_890_000-byte input and on a
/// 95-byte input.
///
/// The 95-byte size is the audit content-ID preimage size (SHA256AuditContentIDVectorTests).
/// The bytes are `sweepInput(95)`; only the size matters for timing. Each run prints
/// `SK_SHA_BENCH` lines with the median, minimum and maximum in milliseconds, and MB/s for
/// the large input. The only assertion is that the digests match their pinned values. No
/// timing is asserted. The suite is serialised so its two measurements never overlap.
///
/// Gated on `SK_SHA_BENCH=1`. Run it through `make test-one`, which passes the caller's
/// environment to the test process.
// slow: env-gated (runs only when SK_SHA_BENCH=1). Each run hashes the 3_890_000-byte input
// `reps` times and the 95-byte input `reps` times 10_000 each, in a Debug build, which takes
// several seconds.
@Suite("SHA256 debug bench",
       .serialized,
       .enabled(if: ProcessInfo.processInfo.environment["SK_SHA_BENCH"] == "1"))
struct SHA256DebugBenchTests {

    /// Repetitions per measurement. Seven repetitions give a median that up to three slow
    /// repetitions cannot move.
    static let reps = 7

    /// Large input: `SHA256.hash` over 3_890_000 bytes, `reps` times. Each repetition is timed
    /// on its own. The digest of every repetition must match.
    // slow: env-gated; each repetition hashes the 3_890_000-byte input in a Debug build.
    @Test("large input: digest matches on every repetition, timings printed")
    func largeInputBench() {
        let input = sweepInput(largeInputLength)
        let clock = ContinuousClock()
        var samplesMs: [Double] = []
        var mismatches = 0
        for _ in 0..<Self.reps {
            var digest: [UInt8] = []
            let elapsed = clock.measure {
                digest = SHA256.hash(input)
            }
            samplesMs.append(millisecondsOf(elapsed))
            if sweepHex(digest) != largeInputDigestHex {
                mismatches += 1
            }
        }
        let summary = BenchSummary(samplesMs: samplesMs)
        // MB is 10^6 bytes, so MB/s is bytes / 10^6 / seconds.
        let megabytesPerSecond = Double(largeInputLength) / 1_000_000 / (summary.medianMs / 1_000)
        print("SK_SHA_BENCH large bytes=\(largeInputLength) reps=\(Self.reps) "
            + "median_ms=\(benchFormat(summary.medianMs)) min_ms=\(benchFormat(summary.minMs)) "
            + "max_ms=\(benchFormat(summary.maxMs)) median_MB_per_s=\(benchFormat(megabytesPerSecond))")
        #expect(mismatches == 0,
                "large input digest differed from the pinned value on \(mismatches) of \(Self.reps) repetitions")
    }

    /// Small input: a 95-byte message hashed 10_000 times per repetition, `reps` repetitions.
    /// The digest of the last hash of each repetition must match its pinned value.
    // slow: env-gated; each repetition hashes the 95-byte input 10_000 times in a Debug build.
    @Test("95-byte input: digest matches on every repetition, timings printed")
    func smallInputBench() {
        let input = sweepInput(95)
        let hashesPerRepetition = 10_000
        let clock = ContinuousClock()
        var samplesMs: [Double] = []
        var mismatches = 0
        for _ in 0..<Self.reps {
            var digest: [UInt8] = []
            let elapsed = clock.measure {
                for _ in 0..<hashesPerRepetition {
                    digest = SHA256.hash(input)
                }
            }
            samplesMs.append(millisecondsOf(elapsed))
            if sweepHex(digest) != sweepDigestsHex[95] {
                mismatches += 1
            }
        }
        let summary = BenchSummary(samplesMs: samplesMs)
        let microsecondsPerHash = summary.medianMs * 1_000 / Double(hashesPerRepetition)
        print("SK_SHA_BENCH small bytes=95 hashes_per_rep=\(hashesPerRepetition) reps=\(Self.reps) "
            + "median_ms=\(benchFormat(summary.medianMs)) min_ms=\(benchFormat(summary.minMs)) "
            + "max_ms=\(benchFormat(summary.maxMs)) median_us_per_hash=\(benchFormat(microsecondsPerHash))")
        #expect(mismatches == 0,
                "95-byte input digest differed from the pinned value on \(mismatches) of \(Self.reps) repetitions")
    }
}
