// codechi:test zut
use super::repointed_task_actions;

const OLD: &str = r"C:\Users\x\AppData\Local\Programs\mootx01\mootx01.exe";
const NEW: &str = r"C:\Users\x\.mootx01\bin\mootx01.exe";
const WSCRIPT: (&str, &str) = ("wscript.exe", r#"//B //Nologo "C:\Users\x\AppData\Local\com.mootx01.ce\mootx01.vbs""#);

fn owned(actions: &[(&str, &str)]) -> Vec<(String, String)> {
    actions.iter().map(|(e, a)| (e.to_string(), a.to_string())).collect()
}

#[test]
fn repointed_task_actions_cases() {
    let cases: [(&str, Vec<(&str, &str)>, Option<Vec<(&str, &str)>>); 5] = [
        ("wscript launcher untouched", vec![WSCRIPT], None),
        ("direct cmd.exe action", vec![("cmd.exe", r#"/c "set MOOTX01_VAULT=1&& "C:\Users\x\AppData\Local\Programs\mootx01\mootx01.exe" serve --http auto""#)],
            Some(vec![("cmd.exe", r#"/c "set MOOTX01_VAULT=1&& "C:\Users\x\.mootx01\bin\mootx01.exe" serve --http auto""#)])),
        ("execute in mixed case", vec![(r"c:\users\X\appdata\local\programs\MOOTX01\mootx01.EXE", "serve")],
            Some(vec![(r"C:\Users\x\.mootx01\bin\mootx01.exe", "serve")])),
        ("one of two changes", vec![WSCRIPT, (r"C:\Users\x\AppData\Local\Programs\mootx01\mootx01.exe", "")],
            Some(vec![WSCRIPT, (r"C:\Users\x\.mootx01\bin\mootx01.exe", "")])),
        ("no actions", vec![], None),
    ];
    for (name, actions, expected) in cases {
        assert_eq!(repointed_task_actions(&owned(&actions), OLD, NEW), expected.map(|e| owned(&e)), "{name}");
    }
}
