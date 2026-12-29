use persistence_kit::schema::Migration;

pub(crate) fn ladder() -> Vec<Migration> {
    vec![
        crate::hop_10_to_19::hop_10_to_19(),
        crate::hop_19_to_20::hop_19_to_20(),
        crate::hop_20_to_21::hop_20_to_21(),
        crate::hop_21_to_22::hop_21_to_22(),
        crate::hop_22_to_23::hop_22_to_23(),
        crate::hop_23_to_24::hop_23_to_24(),
        crate::hop_24_to_25::hop_24_to_25(),
    ]
}
