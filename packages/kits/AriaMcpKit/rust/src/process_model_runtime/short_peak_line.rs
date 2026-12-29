#[cfg(any(feature="arctic-selector",feature="native-classifier",feature="native-recall-compression"))]
pub(crate) fn short_peak_line(package:&str,measured:i64,installed:i64)->String {
    format!("mootx01: {package} receipt peak {measured} is below its installed file bytes, charged its installed file bytes: {installed}")
}

#[cfg(test)]
#[path="short_peak_line_tests.rs"]
mod short_peak_line_tests;
