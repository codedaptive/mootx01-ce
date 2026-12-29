//! Decode helpers the knowledge and journal requests share: limits, non-empty
//! strings, the fact subject, dates, and the strict instant parser.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_integer, optional_string, V2DecodeResult, V2InvalidArgument};

/// Below one is a SYNTAX ERROR and above the ceiling CLAMPS, in both ports.
///
/// The halves are deliberately asymmetric. A zero or negative limit is
/// meaningless and, unchecked, reaches SQLite as `LIMIT -1` — every row — so
/// it is refused. An over-large limit is a caller asking for more than the
/// surface gives, which the ceiling already answers; refusing it hands nothing
/// to a caller who asked for ten thousand instead of handing back the maximum.
pub(super) fn bounded(o: &std::collections::BTreeMap<String,JsonValue>, key:&str, default:usize, maximum:usize)->V2DecodeResult<usize>{ match optional_integer(o,key)? { None=>Ok(default), Some(n) if n>=1 =>Ok((n as usize).min(maximum)), _=>Err(V2InvalidArgument::new(format!("$.{key}"),format!("Argument '{key}' must be at least 1."))) } }
pub(super) fn nonempty(v:&str,key:&str)->V2DecodeResult<String>{ if v.trim().is_empty(){Err(V2InvalidArgument::new(format!("$.{key}"),format!("Argument '{key}' must not be empty.")))}else{Ok(v.to_owned())} }
/// A subject: trimmed, 1 to 120 grapheme clusters, one message for both bounds;
/// the trimmed value is kept.
pub(super) fn fact_subject(v:&str)->V2DecodeResult<String>{ let trimmed=v.trim(); if trimmed.is_empty()||locus_kit::drawer_store::subject_length(trimmed)>locus_kit::drawer_store::SUBJECT_LENGTH_CONTRACT { Err(V2InvalidArgument::new("$.subject",format!("Argument 'subject' must contain 1\u{2013}{} characters.",locus_kit::drawer_store::SUBJECT_LENGTH_CONTRACT))) } else { Ok(trimmed.to_owned()) } }
pub(super) fn optional_nonempty(o:&std::collections::BTreeMap<String,JsonValue>,key:&str)->V2DecodeResult<Option<String>>{ optional_string(o,key)?.map(|v|nonempty(v,key)).transpose() }
/// Journal and fact dates: the accept set without fractional seconds.
pub(super) fn optional_date(o:&std::collections::BTreeMap<String,JsonValue>,key:&str)->V2DecodeResult<Option<i64>>{ optional_string(o,key)?.map(|v|parse_rfc3339(v,key,false)).transpose() }

/// The strict ISO-8601 instant parser behind `rfc3339_millis` (accept set
/// there). The lower kits use epoch milliseconds; this keeps date conversion
/// at the typed boundary and never reads the wall clock.
pub(super) fn parse_rfc3339(value:&str,key:&str,allow_fraction:bool)->V2DecodeResult<i64>{
    let invalid=||V2InvalidArgument::new(format!("$.{key}"),format!("Argument '{key}' must be an ISO-8601 date-time."));
    // Every numeric field is plain ASCII digits of its ISO-8601 fixed width
    // (year 4, the rest 2): no sign (`+2020` is refused)
    // and the year stays inside the calendar arithmetic below (no overflow).
    let fixed=|part:&str,width:usize|part.len()==width&&part.bytes().all(|b|b.is_ascii_digit());
    { let (date,time)=value.split_once('T').ok_or_else(invalid)?; let mut d=date.split('-');
      let ok=d.next().is_some_and(|y|fixed(y,4))&&d.next().is_some_and(|m|fixed(m,2))&&d.next().is_some_and(|dd|fixed(dd,2));
      let clock=time.strip_suffix('Z').unwrap_or_else(||time.char_indices().skip(8).find_map(|(i,c)|matches!(c,'+'|'-').then_some(&time[..i])).unwrap_or(time));
      let mut c=clock.split(':'); let ok=ok&&c.next().is_some_and(|h|fixed(h,2))&&c.next().is_some_and(|m|fixed(m,2))
        &&c.next().is_some_and(|sec|fixed(sec.split_once('.').map_or(sec,|(whole,_)|whole),2));
      if !ok { return Err(invalid()); } }
    let (date,time)=value.split_once('T').ok_or_else(invalid)?;
    let mut d=date.split('-'); let y:i64=d.next().ok_or_else(invalid)?.parse().map_err(|_|invalid())?; let m:i64=d.next().ok_or_else(invalid)?.parse().map_err(|_|invalid())?; let day:i64=d.next().ok_or_else(invalid)?.parse().map_err(|_|invalid())?;
    let leap=(y%4==0&&y%100!=0)||y%400==0;
    let max_day=match m{1|3|5|7|8|10|12=>31,4|6|9|11=>30,2 if leap=>29,2=>28,_=>return Err(invalid())};
    if d.next().is_some()||day<1||day>max_day{return Err(invalid());}
    let (clock,offset)=if let Some(t)=time.strip_suffix('Z'){(t,0)}else{let index=time.char_indices().skip(8).find_map(|(i,c)|matches!(c,'+'|'-').then_some(i)).ok_or_else(invalid)?; let (t,z)=time.split_at(index); let sign=if z.starts_with('+'){1}else{-1}; let digits=&z[1..]; if !digits.is_ascii(){return Err(invalid());} let (oh,om)=match (digits.len(),digits.split_once(':')) { (_,Some(pair))=>pair, (4,None)=>digits.split_at(2), (2,None)=>(digits,"00"), _=>return Err(invalid()) }; if oh.len()!=2||om.len()!=2||!oh.bytes().chain(om.bytes()).all(|b|b.is_ascii_digit()){return Err(invalid());} let h:i64=oh.parse().map_err(|_|invalid())?; let mm:i64=om.parse().map_err(|_|invalid())?; if h>23||mm>59{return Err(invalid());}(t,sign*(h*3600+mm*60))};
    let mut c=clock.split(':'); let hour:i64=c.next().ok_or_else(invalid)?.parse().map_err(|_|invalid())?; let minute:i64=c.next().ok_or_else(invalid)?.parse().map_err(|_|invalid())?; let second_part=c.next().ok_or_else(invalid)?; if c.next().is_some()||hour>23||minute>59{return Err(invalid());} let (second,fraction)=second_part.split_once('.').unwrap_or((second_part,"")); let second:i64=second.parse().map_err(|_|invalid())?; if second>59||(!allow_fraction&&second_part.contains('.'))||(allow_fraction&&second_part.contains('.')&&fraction.is_empty())||!fraction.bytes().all(|b|b.is_ascii_digit()){return Err(invalid());} let millis=if fraction.is_empty(){0}else{let mut digits=fraction.chars().take(3).collect::<String>();while digits.len()<3{digits.push('0');}digits.parse().map_err(|_|invalid())?};
    let y=y-(m<=2) as i64; let era=if y>=0{y}else{y-399}/400; let yoe=y-era*400; let mp=m+if m>2{-3}else{9}; let doy=(153*mp+2)/5+day-1; let doe=yoe*365+yoe/4-yoe/100+doy; let days=era*146097+doe-719468;
    Ok(((days*86400+hour*3600+minute*60+second-offset)*1000)+millis)
}
