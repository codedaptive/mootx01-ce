// codechi:test rit
use std::path::Path;

use mootx01_cli::commands::required_models::RequiredEncoder;

use super::encoder_loaders;

#[test]
fn encoder_loaders_host_only_the_named_encoder() {
    let rows: [(RequiredEncoder, &str, Vec<&str>, Vec<&str>); 3] = [
        (RequiredEncoder::SpanEncoder, "/m/models/arctic-embed-s-w60", vec!["arctic-embed-s-w60"], vec![]),
        (RequiredEncoder::MiniLmSpanEncoder, "/m/models/minilm-l6-v2-w60", vec!["minilm-l6-v2-w60"], vec![]),
        (RequiredEncoder::PairScorer, "/m/models/ms-marco-minilm-l6-cross-v1", vec![], vec!["ms-marco-minilm-l6-cross-v1"]),
    ];
    for (encoder, directory, span_encoders, pair_scorers) in rows {
        let loaders = encoder_loaders(encoder, Path::new(directory));
        assert_eq!(loaders.span_encoders.keys().map(String::as_str).collect::<Vec<_>>(), span_encoders, "{encoder:?}");
        assert_eq!(loaders.pair_scorers.keys().map(String::as_str).collect::<Vec<_>>(), pair_scorers, "{encoder:?}");
    }
}
