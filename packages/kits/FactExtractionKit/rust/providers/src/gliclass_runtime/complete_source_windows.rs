// codechi:test zut
use super::*;
const LABEL: u32 = 50_368;
const SEP: u32 = 50_369;
#[test]
fn labels_and_special_tokens_survive_every_window_and_tail_is_covered() {
    let mut ids=vec![50_281,LABEL,42,SEP];
    ids.extend(100..3100);ids.push(50_282);
    let mut special=vec![0;ids.len()];special[0]=1;*special.last_mut().unwrap()=1;
    let windows=classification_windows(&ids,&special,1024,SEP).unwrap();
    assert_eq!(windows.len(),4);
    let mut covered=std::collections::BTreeSet::new();
    for window in windows {
        assert!(window.len()<=1024);assert_eq!(&window[..4],&ids[..4]);
        assert_eq!(window.last(),ids.last());covered.extend(window[4..window.len()-1].iter().copied());
    }
    assert_eq!(covered,(100..3100).collect());
    assert!(classification_windows(&ids,&special,5,SEP).is_err());
}
#[test]
fn fact_windows_keep_32_token_overlap_and_complete_tail_or_refuse() {
    let mut ids=vec![50_281,LABEL,42,SEP];
    ids.extend(1000..2000);ids.push(50_282);
    let mut special=vec![0;ids.len()];special[0]=1;*special.last_mut().unwrap()=1;
    let windows=classification_windows(&ids,&special,256,SEP).unwrap();
    let mut covered=std::collections::BTreeSet::new();
    for window in &windows {
        assert!(window.len()<=256);assert_eq!(&window[..4],&ids[..4]);
        assert_eq!(window.last(),ids.last());covered.extend(window[4..window.len()-1].iter().copied());
    }
    for pair in windows.windows(2) {
        assert_eq!(&pair[0][pair[0].len()-33..pair[0].len()-1],&pair[1][4..36]);
    }
    assert_eq!(covered,(1000..2000).collect());
    let mut huge=vec![50_281,LABEL,42,SEP];huge.extend(1000..9000);huge.push(50_282);
    let mut mask=vec![0;huge.len()];mask[0]=1;*mask.last_mut().unwrap()=1;
    assert!(classification_windows(&huge,&mask,256,SEP).is_err(),"never silently truncate after 32 windows");
}
#[test]
fn short_source_is_bit_identical_and_excessive_work_is_refused() {
    let ids=[50_281,LABEL,42,SEP,17,50_282];
    assert_eq!(classification_windows(&ids,&[1,0,0,0,0,1],1024,SEP).unwrap(),vec![ids.to_vec()]);
    let mut huge=vec![SEP];huge.extend(std::iter::repeat(7).take(40_000));
    assert!(classification_windows(&huge,&vec![0;huge.len()],1024,SEP).is_err());
}
