// codechi:test zut
use super::*;

#[test]
fn unsafe_link_member_reason_rows() {
    let good_names = [
        "./",
        "./mootx01",
        "./lib/",
        "./lib/libonnxruntime.dylib",
        "./lib/libonnxruntime.1.22.0.dylib",
    ];
    let good_lines = [
        "drwxr-xr-x  0 runner staff       0 Dec  1 10:00 ./",
        "-rwxr-xr-x  0 runner staff    1234 Dec  1 10:00 ./mootx01",
        "drwxr-xr-x  0 runner staff       0 Dec  1 10:00 ./lib/",
        "lrwxr-xr-x  0 runner staff       0 Dec  1 10:00 ./lib/libonnxruntime.dylib -> libonnxruntime.1.22.0.dylib",
        "-rw-r--r--  0 runner staff    5678 Dec  1 10:00 ./lib/libonnxruntime.1.22.0.dylib",
    ];
    let rows: Vec<(&str, Vec<&str>, Vec<&str>, Option<&str>)> = vec![
        (
            "length mismatch",
            vec!["./a", "./b"],
            vec!["-rw-r--r--  0 runner staff 1 Dec  1 10:00 ./a"],
            Some("tar -tf and tar -tvf listings differ in length (2 names, 1 lines)"),
        ),
        (
            "hard link",
            vec!["./a", "./b"],
            vec![
                "-rw-r--r--  0 runner staff 1 Dec  1 10:00 ./a",
                "hrw-r--r--  0 runner staff 0 Dec  1 10:00 ./b link to ./a",
            ],
            Some("hard link member: \"./b\""),
        ),
        (
            "char device",
            vec!["./dev"],
            vec!["crw-r--r--  0 root wheel 1,3 Dec  1 10:00 ./dev"],
            Some("member is not a file, directory or symlink: \"./dev\""),
        ),
        (
            "fifo",
            vec!["./pipe"],
            vec!["prw-r--r--  0 runner staff 0 Dec  1 10:00 ./pipe"],
            Some("member is not a file, directory or symlink: \"./pipe\""),
        ),
        (
            "symlink without arrow",
            vec!["./lib/x"],
            vec!["lrwxr-xr-x  0 runner staff 0 Dec  1 10:00 ./lib/x"],
            Some("symlink listing does not have exactly one ' -> ': \"./lib/x\""),
        ),
        (
            "symlink with two arrows",
            vec!["./a -> b"],
            vec!["lrwxr-xr-x  0 runner staff 0 Dec  1 10:00 ./a -> b -> c"],
            Some("symlink listing does not have exactly one ' -> ': \"./a -> b\""),
        ),
        (
            "member under a link",
            vec!["lib", "lib/x"],
            vec![
                "lrwxr-xr-x  0 runner staff 0 Dec  1 10:00 lib -> /tmp",
                "-rw-r--r--  0 runner staff 1 Dec  1 10:00 lib/x",
            ],
            Some("member lies under a symlink member: \"lib/x\""),
        ),
        (
            "case-folded member under a link",
            vec!["Lib", "./lib//x"],
            vec![
                "lrwxr-xr-x  0 runner staff 0 Dec  1 10:00 Lib -> /tmp",
                "-rw-r--r--  0 runner staff 1 Dec  1 10:00 ./lib//x",
            ],
            Some("member lies under a symlink member: \"./lib//x\""),
        ),
        ("good release", good_names.to_vec(), good_lines.to_vec(), None),
    ];
    for (row, names, lines, expected) in rows {
        assert_eq!(
            unsafe_link_member_reason(&names, &lines).as_deref(),
            expected,
            "row: {row}"
        );
    }
}
