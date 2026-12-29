// codechi:test rit
//! Port parity: the text rule (scalars, split on U+000A) and the insert rule.

use std::collections::BTreeMap;
use serving_lib::JsonValue;

use super::support::{
    create_through_call, expect_ok, expect_refusal, memory_call, session_with_memory, stored_content, text,
};

// --- Text rule: scalars, split on U+000A ---

#[test]
fn crlf_view_keeps_carriage_return_on_its_line() {
    let session = session_with_memory();
    create_through_call(&session, "/memories/crlf.txt", "a\r\nb\r\n");
    let reply = expect_ok(
        memory_call(&session, &args! {"command" => "view", "path" => "/memories/crlf.txt"}),
        "view /memories/crlf.txt",
    );
    let lines: Vec<&str> = text(&reply).split('\n').collect();
    assert_eq!(lines.len(), 4, "a header and three numbered lines; got {:?}", text(&reply));
    assert_eq!(lines[1], "     1\ta\r", "line 1 keeps its carriage return");
    assert_eq!(lines[2], "     2\tb\r", "line 2 keeps its carriage return");
    assert_eq!(lines[3], "     3\t", "the empty line after the final line feed is line 3");
}

#[test]
fn crlf_insert_splits_on_line_feed_only() {
    let session = session_with_memory();
    create_through_call(&session, "/memories/crlf2.txt", "a\r\nb\r\n");
    expect_ok(
        memory_call(&session, &args! {"command" => "insert", "path" => "/memories/crlf2.txt", "insert_line" => 1, "insert_text" => "X"}),
        "insert after line 1",
    );
    assert_eq!(stored_content(&session, "/memories/crlf2.txt"), "a\r\nX\nb\r\n");
}

#[test]
fn crlf_multiple_match_line_list_names_each_line() {
    let session = session_with_memory();
    create_through_call(&session, "/memories/crlf3.txt", "x\r\ny\r\nx\r\n");
    let reply = memory_call(
        &session,
        &args! {"command" => "str_replace", "path" => "/memories/crlf3.txt", "old_str" => "x\r", "new_str" => "z"},
    )
    .expect("str_replace must not be a JSON-RPC error");
    expect_refusal(
        &reply,
        "No replacement was performed. Multiple occurrences of old_str `x\r` in lines: 1, 3. Please ensure it is unique",
    );
    assert_eq!(stored_content(&session, "/memories/crlf3.txt"), "x\r\ny\r\nx\r\n", "nothing is replaced");
}

#[test]
fn combining_mark_str_replace_finds_base_letter() {
    let session = session_with_memory();
    create_through_call(&session, "/memories/cafe.txt", "cafe\u{301}");
    let reply = expect_ok(
        memory_call(&session, &args! {"command" => "str_replace", "path" => "/memories/cafe.txt", "old_str" => "e", "new_str" => "E"}),
        "str_replace e with E",
    );
    assert_eq!(text(&reply), "The memory file has been edited.");
    assert_eq!(stored_content(&session, "/memories/cafe.txt"), "cafE\u{301}");
}

#[test]
fn combining_mark_str_replace_precomposed_is_not_found() {
    let session = session_with_memory();
    create_through_call(&session, "/memories/pre.txt", "e\u{301}");
    let reply = memory_call(
        &session,
        &args! {"command" => "str_replace", "path" => "/memories/pre.txt", "old_str" => "\u{E9}", "new_str" => "x"},
    )
    .expect("str_replace must not be a JSON-RPC error");
    expect_refusal(
        &reply,
        "No replacement was performed, old_str `\u{E9}` did not appear verbatim in /memories/pre.txt.",
    );
    assert_eq!(stored_content(&session, "/memories/pre.txt"), "e\u{301}", "nothing is replaced");
}

// --- Insert rule ---

#[test]
fn insert_text_double_newline_keeps_one_empty_line() {
    let session = session_with_memory();
    create_through_call(&session, "/memories/dbl.txt", "L1\nL2");
    expect_ok(
        memory_call(&session, &args! {"command" => "insert", "path" => "/memories/dbl.txt", "insert_line" => 1, "insert_text" => "a\n\n"}),
        "insert a double newline after line 1",
    );
    assert_eq!(stored_content(&session, "/memories/dbl.txt"), "L1\na\n\nL2");
}

#[test]
fn insert_at_line_zero_of_newline_only_file_strips_one_newline() {
    // The runner refuses an empty file, so the content is "\n": lines
    // ["", ""]. "text\n\n" loses one trailing LF, giving lines ["text", ""],
    // spliced at line 0: ["text", "", "", ""].
    let session = session_with_memory();
    create_through_call(&session, "/memories/nl.txt", "\n");
    expect_ok(
        memory_call(&session, &args! {"command" => "insert", "path" => "/memories/nl.txt", "insert_line" => 0, "insert_text" => "text\n\n"}),
        "insert at line 0 of a newline-only file",
    );
    assert_eq!(stored_content(&session, "/memories/nl.txt"), "text\n\n\n");
}

/// A whole-valued JSON double (1.0) is an integer for insert_line:
/// the insert succeeds exactly as the integer 1 does.
#[test]
fn integer_valued_double_insert_line_is_accepted() {
    let session = session_with_memory();
    create_through_call(&session, "/memories/d.txt", "L1\nL2");
    expect_ok(
        memory_call(&session, &args! {"command" => "insert", "path" => "/memories/d.txt", "insert_line" => 1.0, "insert_text" => "X"}),
        "insert at the whole double 1.0",
    );
    assert_eq!(stored_content(&session, "/memories/d.txt"), "L1\nX\nL2");
}
