#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptAnswer {
    Yes,
    No,
    All,
}

impl PromptAnswer {
    pub fn yes_no(line: &str) -> Self {
        match line.trim().to_lowercase().as_str() {
            "y" | "yes" => Self::Yes,
            _ => Self::No,
        }
    }

    pub fn sweep(line: &str) -> Self {
        if line.trim().to_lowercase() == "all" {
            Self::All
        } else {
            Self::yes_no(line)
        }
    }
}

#[cfg(test)]
#[path = "prompt_answer_tests.rs"]
mod tests;
