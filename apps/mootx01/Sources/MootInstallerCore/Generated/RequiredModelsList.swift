// RequiredModelsList.swift
//
// .generated: DO NOT EDIT BY HAND. Byte copy of distribution/required-models.tsv,
// written by `python3 tools/encoder-models/required_models.py swift`;
// `make check-required-models` fails when the two differ. The Swift package
// cannot reach a file outside apps/mootx01, so the list travels as this
// literal; the Rust port reads the same file with include_str!.

/// The required-model list, verbatim (see `RequiredModels` in the mootx01 target).
public enum RequiredModelsList {
    /// The text of distribution/required-models.tsv.
    public static let tsv = #"""
# required-models.tsv: the model packages every mootx01 install must carry.
#
# The one list of the required set. Readers: the Rust port (include_str! in
# apps/mootx01/rust/src/commands/required_models.rs), the Swift port (the
# generated literal apps/mootx01/Sources/MootInstallerCore/Generated/
# RequiredModelsList.swift, kept equal by `make check-required-models`),
# install.sh and install.ps1 (beside the script, as distribution/minisign.pub),
# tools/encoder-models/fetch-release.sh (the release build and install-local.sh).
# Each package installs at <prefix>/share/mootx01/models/<model_id>/, the
# installed share the encoder resolver reads.
#
# One package per line, six tab-separated columns:
#   model_id  platform  release_tag  asset  tarball_sha256  files
# platform: apple (the Swift port, macOS) or linux (the Rust port on every
# platform; Windows uses the linux assets). The asset is fetched from
# https://github.com/<repo>/releases/download/<release_tag>/<asset>.
# mootx01's required-model step: each asset is fetched anonymously first; on a
# 401 or 404 it is fetched again with gh's token or GH_TOKEN through the REST
# asset API (https://api.github.com/repos/<repo>/releases/assets/<id>). The
# token goes to api.github.com only, never to the storage host the API
# redirects to. With no credentials, a 401 or 404 is reported as "unauthorized
# or missing". install.ps1 fetches anonymously only;
# tools/encoder-models/fetch-release.sh uses gh, then GH_TOKEN, then an
# anonymous request.
# files: comma-separated pins, every file or directory the package must hold:
#   path=<sha256>       a regular file and its sha256
#   path=dir:<sha256>   a directory and its mootx01-directory-sha256-v1 digest
#                       (tools/encoder-models/manifest_tools.py directory_sha256)
# Lines starting with # and blank lines are ignored.
arctic-embed-s-w60	apple	models-arctic-embed-s-w60-v2	arctic-embed-s-w60-apple-85553b9a.tar.gz	44516e7ae6404acd307645f0daca1f4709553684368df593b33562bdba8ba28b	vocab.txt=07eced375cec144d27c900241f3e339478dec958f92fddbc551f295c992038a3,ArcticEmbedS-embed.aimodel=dir:85553b9aefd99be043db336ba2941b389ee4a2387e6d7fbca2fa6033f42f099b,ArcticEmbedS-encode.aimodel=dir:238f5c54fcfa1c0b5102a19c4ab3e225669fb7f80969fb99a1fbf203b9158f39
arctic-embed-s-w60	linux	models-arctic-embed-s-w60-v2	arctic-embed-s-w60-onnx-31e0ca8f.tar.gz	d24ff2f48de0e39d673520434ef3fe38a1940b652e6de2a3db2f9d58d78a2b81	vocab.txt=07eced375cec144d27c900241f3e339478dec958f92fddbc551f295c992038a3,ArcticEmbedS=dir:31e0ca8f9cefec4639d1d58e9007d84193032cf0dce266c223bd8a927bd687be
gliclass-instruct-edge-v1	apple	models-gliclass-instruct-edge-v1	gliclass-instruct-edge-v1-apple.tar.gz	79ae69b75fff89cc274b41db5219c5e3c2f684315e338ee61991072efca745a2	model.aimodel=dir:9dfe98ed6e745f7740aeb353ee66059b72bb4e16f55afa4b12b7ec20ca287f6c,model.aimodel.export-receipt.json=aa5c8f23ca1f2965e5923a4a04e5cfbe255644eeca1822813bce9aa9fc9a4388,tokenizer.json=879c2bc610c79b03a3fb72e1e80b6d966615b957bdaedf137f1e87270c90935b
gliclass-instruct-edge-v1	linux	models-gliclass-instruct-edge-v1	gliclass-instruct-edge-v1-onnx.tar.gz	c727911657077533c378346ede01db84c5d27dc259ce8355a75a43bf02e4f8b4	model.onnx=2f579e236dd713c703539801ff63619142d99cf1828d23b7572c70bcb7adc87f,FGZ-instruct-edge-onnx-fp16-digits-c14-l1024-omega-0b4efe01-r5.weights=29894b4ea6091b22c72a09499309eb12196a716aeee62128d8fca79b40e4e0d2,tokenizer.json=879c2bc610c79b03a3fb72e1e80b6d966615b957bdaedf137f1e87270c90935b
llmlingua2-mbert-v1	apple	models-llmlingua2-mbert-v1	llmlingua2-mbert-v1-apple.tar.gz	9abddd3750ac16188c6da052713e38b06dcd966199c22b3f5f28628bb89e49d6	model.aimodel=dir:8f0fe6dc92341a698c73e44f9d345259e9af1f5d061b03fbf566fbe465a923e5,tokenizer.json=bf1b59b7b11c95f194f51708d918eea378e09d05f84c0e1656dc5180e8117088,cl100k_base.tiktoken=223921b76ee99bde995b7ff738513eef100fb51d18c93597a113bcffe865b2a7
llmlingua2-mbert-v1	linux	models-llmlingua2-mbert-v1	llmlingua2-mbert-v1-onnx.tar.gz	82a56ec9cfcbb68979e79c92f2e9e0d9f02fa534a5eb3689a9e9f214a1be1821	COL-small-onnx-fp16-digits-r1_l512.onnx=4d55177fcb78db0b4c3ae9126a2a5e14da0200f2da0434e0b278d943eb254ec4,COL-small-onnx-fp16-digits.weights=a6ab44b18c584a0e99ff6c40196432e9af0813ef7cf71b883b1eaafabd6ad060,tokenizer.json=bf1b59b7b11c95f194f51708d918eea378e09d05f84c0e1656dc5180e8117088,cl100k_base.tiktoken=223921b76ee99bde995b7ff738513eef100fb51d18c93597a113bcffe865b2a7
minilm-l6-v2-w60	linux	models-minilm-l6-v2-w60	minilm-l6-v2-w60-onnx.tar.gz	98e4729e4904afa51aefec5c03e026a7414277b570fcb161189ed02eac037673	vocab.txt=07eced375cec144d27c900241f3e339478dec958f92fddbc551f295c992038a3,MiniLM-L6-v2=dir:b808028465db4b0caf6820d3c2f52ff4ec6be42734e07d5ce8921c443c9e7ea7
ms-marco-minilm-l6-cross-v1	apple	models-ms-marco-minilm-l6-cross-v1	ms-marco-minilm-l6-cross-v1-apple-b62a5277.tar.gz	cef910462c31f4ce660e6b02fd5b51827875bdc45ae33958713f8f08099a4213	vocab.txt=07eced375cec144d27c900241f3e339478dec958f92fddbc551f295c992038a3,MsMarcoMinilmL6CrossV1-embed.aimodel=dir:b62a527793b5fe0e3d2f6cde90d2e052a1f1e9e502f4680b932b72dfdc692df5,MsMarcoMinilmL6CrossV1-encode.aimodel=dir:523425090e37d30158e3ce3dc283ee5e37c3684827e818013d56174dac1b3704
ms-marco-minilm-l6-cross-v1	linux	models-ms-marco-minilm-l6-cross-v1	ms-marco-minilm-l6-cross-v1-onnx.tar.gz	92ccd86c7b16e3f833a772840c3d9209d4e2fbefef5b8e15a0f9a5b2a87bf7ab	vocab.txt=07eced375cec144d27c900241f3e339478dec958f92fddbc551f295c992038a3,MsMarcoMinilmL6CrossV1=dir:d2315fc5201c2c82dd39125d648c3b151afd95339ceddc105198311f67b8183a
"""#
}
