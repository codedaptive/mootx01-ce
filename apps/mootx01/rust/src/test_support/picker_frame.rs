pub fn picker_frame(tag: &str, marks: &str) -> String {
    let mark: Vec<char> = marks.chars().collect();
    format!(
        "Select agents to configure (numbers toggle, 'a' all, enter confirms):\n   1. [{}] Claude Code{tag}\n   2. [{}] Cline\n   3. [{}] Continue (VS Code / JetBrains){tag}\n> ",
        mark[0], mark[1], mark[2]
    )
}
