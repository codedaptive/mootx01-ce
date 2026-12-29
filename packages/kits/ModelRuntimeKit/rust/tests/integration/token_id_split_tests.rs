// codechi:test zit
// TokenIdSplit's digit planes, worked by hand from the forms' formulas
// (hi * 256 + lo; (high * 64 + mid) * 64 + low). Swift twin: `tokenIDSplitDigits`.
use model_runtime_kit::{RuntimeFailure, TokenIdSplit};

#[test]
fn token_id_split_digits() {
    let rows: [(&str, TokenIdSplit, i64, Result<Vec<u16>, RuntimeFailure>); 16] = [
        ("hiLo 0", TokenIdSplit::HiLo, 0, Ok(vec![0, 0])),
        ("hiLo 255", TokenIdSplit::HiLo, 255, Ok(vec![0, 255])),
        ("hiLo 256", TokenIdSplit::HiLo, 256, Ok(vec![1, 0])),
        ("hiLo 119_546", TokenIdSplit::HiLo, 119_546, Ok(vec![466, 250])),
        ("hiLo 250_001", TokenIdSplit::HiLo, 250_001, Ok(vec![976, 145])),
        ("hiLo 524_287", TokenIdSplit::HiLo, 524_287, Ok(vec![2047, 255])),
        ("hiLo 524_288", TokenIdSplit::HiLo, 524_288, Err(RuntimeFailure::InferenceFailed)),
        ("hiLo -1", TokenIdSplit::HiLo, -1, Err(RuntimeFailure::InferenceFailed)),
        ("base64 0", TokenIdSplit::Base64, 0, Ok(vec![0, 0, 0])),
        ("base64 255", TokenIdSplit::Base64, 255, Ok(vec![0, 3, 63])),
        ("base64 256", TokenIdSplit::Base64, 256, Ok(vec![0, 4, 0])),
        ("base64 119_546", TokenIdSplit::Base64, 119_546, Ok(vec![29, 11, 58])),
        ("base64 250_001", TokenIdSplit::Base64, 250_001, Ok(vec![61, 2, 17])),
        ("base64 8_388_607", TokenIdSplit::Base64, 8_388_607, Ok(vec![2047, 63, 63])),
        ("base64 8_388_608", TokenIdSplit::Base64, 8_388_608, Err(RuntimeFailure::InferenceFailed)),
        ("base64 -1", TokenIdSplit::Base64, -1, Err(RuntimeFailure::InferenceFailed)),
    ];
    for (name, split, id, expected) in rows {
        // One id in, so each plane holds one digit: the expected digit list is the planes' only column.
        let planes = split.digits(&[id]);
        let expected = expected.map(|digits| digits.into_iter().map(|digit| vec![digit]).collect::<Vec<_>>());
        assert_eq!(planes, expected, "{name}");
    }
    assert_eq!(TokenIdSplit::HiLo.digits(&[0, 256, 119_546]), Ok(vec![vec![0, 1, 466], vec![0, 0, 250]]),
        "hiLo planes in id order");
    assert_eq!(TokenIdSplit::HiLo.digits(&[1, 524_288]), Err(RuntimeFailure::InferenceFailed),
        "hiLo one bad id refuses the call");
}
