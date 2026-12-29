use super::inference_failure;
use model_runtime_kit::RuntimeFailure;

const MAX_WINDOWS: usize = 32;

pub fn classification_windows(ids:&[u32],special:&[u32],limit:usize,text_token_id:u32)->Result<Vec<Vec<u32>>,RuntimeFailure>{
    if ids.len()!=special.len() {return Err(inference_failure("token IDs and special mask lengths differ"));}
    let start=ids.iter().position(|id|*id==text_token_id)
        .ok_or_else(||inference_failure(format!("missing source marker {text_token_id} in {} tokens",ids.len())))?+1;
    let mut end=ids.len();
    while end>start && special[end-1]!=0 {end-=1;}
    let overhead=start+ids.len()-end;
    let capacity=limit.checked_sub(overhead).filter(|n|*n>0).ok_or(RuntimeFailure::RequestLimitExceeded)?;
    if ids.len()<=limit {return Ok(vec![ids.to_vec()]);}
    let overlap=32.min(capacity/4);let stride=capacity-overlap;
    let text_length=end-start;
    if text_length>capacity+stride*(MAX_WINDOWS-1) {return Err(RuntimeFailure::RequestLimitExceeded);}
    let mut windows=Vec::new();let mut cursor=start;
    while cursor<end {
        let stop=(cursor+capacity).min(end);
        let mut window=Vec::with_capacity(overhead+stop-cursor);
        window.extend_from_slice(&ids[..start]);window.extend_from_slice(&ids[cursor..stop]);
        window.extend_from_slice(&ids[end..]);windows.push(window);
        if stop==end {break;}
        cursor=stop-overlap;
    }
    Ok(windows)
}
