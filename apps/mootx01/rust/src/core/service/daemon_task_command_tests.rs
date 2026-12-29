// codechi:test zit
use super::*;

#[test]
fn daemon_task_command_shapes() {
    // vault-on: cmd wrapper for MOOTX01_VAULT=1
    let (exe, arg) = daemon_task_command(r"C:\Users\b\AppData\Local\Programs\mootx01\mootx01.exe", true);
    assert_eq!(exe, "cmd.exe");
    assert!(arg.contains("set MOOTX01_VAULT=1"));
    assert!(arg.contains(&format!("set MOOTX01_ENCODE_THREADS={}&&", install_encode_threads())));
    assert!(arg.contains("serve --http auto"));
    // Nothing about the estate travels in the task: the catalog names it.
    assert!(!arg.contains("MOOTX01_DATA_DIR"));

    // vault-off
    let (_, arg_off) = daemon_task_command(r"C:\p\mootx01.exe", false);
    assert!(arg_off.contains("set MOOTX01_VAULT=0"));
    assert!(!arg_off.contains("MOOTX01_VAULT=1"));
}
