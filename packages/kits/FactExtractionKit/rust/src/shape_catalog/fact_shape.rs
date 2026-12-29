#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactShape {
    pub id: &'static str,
    pub criterion: &'static str,
    pub predicates: &'static [&'static str],
    pub question_operations: &'static [&'static str],
    pub benchmark_families: &'static [&'static str],
}
