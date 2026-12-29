use super::*;

/// The padded 512-position ids and mask of `input` and its length. Refused
/// (`InferenceFailed`) unless the window is 3..=512 ids framed by `special`
/// (BOS, EOS, PAD) under a one-prefix mask, and every id is below `vocabulary`.
pub(super) fn prepare(input: ScoreInput, special:(u32,u32,u32), vocabulary:u32) -> Result<(Vec<i64>,Vec<i64>,usize),RuntimeFailure> {
    let n=input.ids.len();
    if !(3..=512).contains(&n) || input.ids.iter().any(|&x|x>=vocabulary) {return Err(RuntimeFailure::InferenceFailed);}
    let mask=input.attention_mask.unwrap_or_else(||vec![1;n]);
    if mask.len()!=n || mask.iter().any(|&x|x>1) {return Err(RuntimeFailure::InferenceFailed);}
    let valid=mask.iter().take_while(|&&x|x==1).count();
    if valid<3 || mask[valid..].iter().any(|&x|x!=0) || input.ids[0]!=special.0
        || (valid<512 && input.ids[valid-1]!=special.1) || input.ids[valid..].iter().any(|&x|x!=special.2) {
        return Err(RuntimeFailure::InferenceFailed);
    }
    let padding=512-n;
    let ids=input.ids.into_iter().map(i64::from).chain(std::iter::repeat(special.2 as i64).take(padding)).collect();
    let mask=mask.into_iter().map(i64::from).chain(std::iter::repeat(0).take(padding)).collect();
    Ok((ids,mask,n))
}
