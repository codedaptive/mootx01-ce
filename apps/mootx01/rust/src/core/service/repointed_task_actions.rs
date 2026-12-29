use super::repointed_text::repointed_text;

pub fn repointed_task_actions(actions: &[(String, String)], old_exe: &str, new_exe: &str) -> Option<Vec<(String, String)>> {
    let mut changed = false;
    let repointed = actions.iter().map(|(execute, arguments)| {
        let (new_execute, new_arguments) = (repointed_text(execute, old_exe, new_exe), repointed_text(arguments, old_exe, new_exe));
        changed |= new_execute.is_some() || new_arguments.is_some();
        (new_execute.unwrap_or_else(|| execute.clone()), new_arguments.unwrap_or_else(|| arguments.clone()))
    }).collect();
    changed.then_some(repointed)
}

#[cfg(test)]
#[path = "repointed_task_actions_tests.rs"]
mod tests;
