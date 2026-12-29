use std::io::BufRead;

pub(crate) fn read_answer_line(input: &mut impl BufRead) -> String {
    let mut buf = Vec::new();
    match input.read_until(b'\n', &mut buf) {
        Ok(_) => String::from_utf8_lossy(&buf).into_owned(),
        Err(_) => String::new(),
    }
}

#[cfg(test)]
#[path = "read_answer_line_tests.rs"]
mod tests;
