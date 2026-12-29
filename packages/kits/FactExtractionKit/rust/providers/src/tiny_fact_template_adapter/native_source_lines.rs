use super::native_text::native_name;

/// Accept model values only after finding their complete assertion in the
/// original text. A source line is sliced verbatim; no missing quote is invented.
pub(super) struct NativeSourceLine<'a> { pub(super) body: &'a str, pub(super) speaker: Option<&'a str>, pub(super) start: usize, pub(super) end: usize, pub(super) scoped: bool }

pub(super) fn native_source_lines(source:&str)->Vec<NativeSourceLine<'_>> {
    let mut offset=0;let mut speaker=None;let mut scoped=false;
    source.split('\n').map(|original| {
        let mut body=native_timestamp_body(original.trim());
        if let Some((label,rest))=body.split_once(':') {
            if native_name(label) || ["user","assistant"].contains(&label) {
                speaker=Some(label);body=native_timestamp_body(rest.trim());
                // A new real conversation turn ends the previous turn's quoted
                // scope. Assistant continuations of an explicit roleplay stay scoped.
                if label!="assistant" {scoped=false;}
            }
        }
        let lower=body.to_lowercase();
        if ["role play","roleplay","role-play","practice a conversation","act as ","translate ","imagine this","pretend ","fictional","hypothetical"]
            .iter().any(|marker|lower.contains(marker)) {scoped=true;}
        let line=NativeSourceLine {body,speaker,start:offset,end:offset+original.len(),scoped};
        offset+=original.len()+1;line
    }).collect()
}

fn native_timestamp_body(line:&str)->&str {
    let Some((prefix,body))=line.split_once(" — ") else {return line;};
    let stamp=if let Some((stamp,location))=prefix.split_once(" (") {
        let Some(place)=location.strip_suffix(')') else {return line;};
        if place.is_empty() || place.chars().count()>120 || place.contains(['(',')','\n','\r']) {return line;}
        stamp
    } else {prefix};
    if native_iso_stamp(stamp) {body.trim()} else {line}
}

fn native_iso_stamp(stamp:&str)->bool {
    let bytes=stamp.as_bytes();
    let number=|start:usize,end:usize|->Option<u32> {
        let digits=bytes.get(start..end)?;
        if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {return None;}
        Some(digits.iter().fold(0,|n,b|n*10+u32::from(*b-b'0')))
    };
    if bytes.len()<10 || bytes[4]!=b'-' || bytes[7]!=b'-' {return false;}
    let (Some(year),Some(month),Some(day))=(number(0,4),number(5,7),number(8,10)) else {return false;};
    if year==0 || !(1..=12).contains(&month) {return false;}
    let leap=year%400==0 || (year%4==0 && year%100!=0);
    let days=[31,if leap {29}else{28},31,30,31,30,31,31,30,31,30,31];
    if day==0 || day>days[month as usize-1] {return false;}
    if bytes.len()==10 {return true;}
    if bytes.len()<16 || bytes[10]!=b'T' || bytes[13]!=b':' {return false;}
    if !number(11,13).is_some_and(|v|v<24) || !number(14,16).is_some_and(|v|v<60) {return false;}
    let mut cursor=16;
    if bytes.get(cursor)==Some(&b':') {
        if !number(cursor+1,cursor+3).is_some_and(|v|v<60) {return false;} cursor+=3;
        if bytes.get(cursor)==Some(&b'.') {
            cursor+=1;let begin=cursor;
            while bytes.get(cursor).is_some_and(u8::is_ascii_digit) {cursor+=1;}
            if cursor==begin || cursor-begin>9 {return false;}
        }
    }
    if cursor==bytes.len() {return true;}
    if bytes.get(cursor)==Some(&b'Z') {return cursor+1==bytes.len();}
    matches!(bytes.get(cursor),Some(b'+')|Some(b'-')) && cursor+6==bytes.len()
        && bytes.get(cursor+3)==Some(&b':') && number(cursor+1,cursor+3).is_some_and(|v|v<24)
        && number(cursor+4,cursor+6).is_some_and(|v|v<60)
}
