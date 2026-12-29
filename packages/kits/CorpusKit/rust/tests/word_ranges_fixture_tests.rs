// codechi:test zit
use corpus_kit::encoder::spanner;
use serde::Deserialize;

#[derive(Deserialize)]
struct Fixture {
    unit: String,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    content: String,
    words: Vec<String>,
    ranges: Vec<[usize; 2]>,
    spans: Option<Vec<Span>>,
}

#[derive(Deserialize)]
struct Span {
    start: usize,
    end: usize,
    text: String,
}

fn fixture() -> Fixture {
    serde_json::from_slice(include_bytes!("../../Tests/SharedVectors/word_range_vectors.json"))
        .expect("word range vectors must parse")
}

#[test]
fn words_match_fixture_cross_port() {
    let fixture = fixture();
    assert_eq!(fixture.cases.len(), 14);
    assert_eq!(fixture.unit.as_bytes(), b"utf8_byte_offsets");
    for case in fixture.cases {
        let actual = spanner::words(&case.content);
        assert_eq!(
            actual.iter().map(|word| word.as_bytes()).collect::<Vec<_>>(),
            case.words.iter().map(|word| word.as_bytes()).collect::<Vec<_>>(),
            "{}", case.name
        );
    }
}

#[test]
fn word_ranges_match_fixture_cross_port() {
    for case in fixture().cases {
        let actual: Vec<_> = spanner::word_ranges(&case.content)
            .iter().map(|range| [range.start, range.end]).collect();
        assert_eq!(actual, case.ranges, "{}", case.name);
    }
}

#[test]
fn word_ranges_reproduce_words_cross_port() {
    let cases = fixture().cases;
    let joined_content = cases.iter().map(|case| case.content.as_str()).collect::<Vec<_>>().join(" ");
    let joined_words = cases.iter().flat_map(|case| case.words.iter().cloned()).collect::<Vec<_>>();
    let inputs = cases.iter().map(|case| (case.name.as_str(), case.content.as_str(), case.words.as_slice()))
        .chain(std::iter::once(("joined", joined_content.as_str(), joined_words.as_slice())));

    for (name, content, words) in inputs {
        let ranges = spanner::word_ranges(content);
        assert_eq!(ranges.len(), words.len(), "{name}");
        assert_eq!(ranges.len(), spanner::words(content).len(), "{name}");
        let mut previous_end = 0;
        for (index, range) in ranges.iter().enumerate() {
            assert!(previous_end <= range.start && range.start <= range.end && range.end <= content.len(), "{name}: {range:?}");
            assert!(content.is_char_boundary(range.start) && content.is_char_boundary(range.end), "{name}: {range:?}");
            let actual = spanner::words(&content[range.clone()]);
            assert_eq!(actual.iter().map(|word| word.as_bytes()).collect::<Vec<_>>(), vec![words[index].as_bytes()], "{name}: {range:?}");
            previous_end = range.end;
        }
    }
}

#[test]
fn word_ranges_slice_verbatim_span_cross_port() {
    for case in fixture().cases {
        let ranges = spanner::word_ranges(&case.content);
        for span in case.spans.unwrap_or_default() {
            assert!(span.start < span.end && span.end <= ranges.len(), "{}", case.name);
            let lower = ranges[span.start].start;
            let upper = ranges[span.end - 1].end;
            assert!(lower <= upper && upper <= case.content.len(), "{}", case.name);
            assert_eq!(&case.content.as_bytes()[lower..upper], span.text.as_bytes(), "{}", case.name);
        }
    }
}
