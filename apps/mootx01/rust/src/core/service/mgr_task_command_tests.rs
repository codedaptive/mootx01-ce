// codechi:test zut
use super::*;

#[test]
fn mgr_task_command_does_not_embed_token() {
    let token = "0123456789abcdef0123456789abcdef";
    let (exe, arg) = mgr_task_command(r"C:\p\moot-mgr.exe", token);
    assert_eq!(exe, r"C:\p\moot-mgr.exe");
    assert_eq!(arg, "serve");
    assert!(!exe.contains(token));
    assert!(!arg.contains(token));
    assert!(!arg.contains("MOOT_MGR_CONTROL_TOKEN"));
}
