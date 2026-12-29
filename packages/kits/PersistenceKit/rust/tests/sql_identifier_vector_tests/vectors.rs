// codechi:test zit
//! V-ACCEPT and V-REFUSE: one test per identifier vector, from the macros in the root.

use persistence_kit::error::{validate_sql_identifier, StorageError};

// ─────────────────────────────────────────────────────────────────
// V-ACCEPT: the validator returns Ok for each name
// ─────────────────────────────────────────────────────────────────

accept_vector!(
    v_accept_single_letter,
    "a",
    "A single letter is the shortest valid name: the first-scalar rule alone."
);
accept_vector!(
    v_accept_underscore_alone,
    "_",
    "An underscore alone is valid: `_` is in the first-scalar set."
);
accept_vector!(
    v_accept_upper_then_digit,
    "Z9",
    "Upper case first, then a digit: both sets are checked, not only lower case."
);
accept_vector!(
    v_accept_mixed_case_underscore_digit,
    "A_b9",
    "Mixed case, an underscore and a digit in the body."
);
accept_vector!(
    v_accept_dataset_store_name,
    "ds_0123456789abcdef0123456789abcdef",
    "The shape of a dataset-store table name: `ds_` plus 32 hex digits."
);
accept_vector!(
    v_accept_reserved_audit_name,
    "_storagekit_audit",
    "A reserved-looking name the audit layer uses; the validator must not special-case it away."
);
accept_vector!(
    v_accept_trigger_style_name,
    "trg_t_ai",
    "The shape of a trigger name derived from a table name (`trg_<t>_ai`)."
);
accept_vector!(
    v_accept_underscore_then_letter,
    "_a",
    "An underscore first, then one letter: the first-scalar set with the shortest body."
);
accept_vector!(
    v_accept_upper_digit_underscore_lower,
    "A1_b",
    "Upper case first, a digit then an underscore in the body, then a lower-case letter."
);
accept_vector!(
    v_accept_dataset_store_short_hex,
    "ds_0123abcd",
    "The shape of a dataset-store table name with a short hex run after `ds_`."
);

// ─────────────────────────────────────────────────────────────────
// V-REFUSE: the validator returns InvalidIdentifier naming the input
// ─────────────────────────────────────────────────────────────────

refuse_vector!(
    v_refuse_empty_name,
    "",
    "The empty name: nothing to quote, and no first scalar to check."
);
refuse_vector!(
    v_refuse_leading_digit,
    "9a",
    "A digit first: outside `[A-Za-z_]`, a valid body scalar but not a valid start."
);
refuse_vector!(
    v_refuse_hyphen,
    "a-b",
    "A hyphen is a body scalar outside `[A-Za-z0-9_]`."
);
refuse_vector!(
    v_refuse_space,
    "a b",
    "A space: the name would split into two tokens in a bare SQL position."
);
refuse_vector!(
    v_refuse_double_quote_in_body,
    "a\"b",
    "A double quote: the scalar that closes a quoted identifier early."
);
refuse_vector!(
    v_refuse_lone_double_quote,
    "\"",
    "A lone double quote: the shortest name that breaks a quoted identifier."
);
refuse_vector!(
    v_refuse_double_quote_before_combining_accent,
    "q\"\u{301}t",
    "A double quote followed by a combining accent. The accent is a separate scalar, so the quote is still refused."
);
refuse_vector!(
    v_refuse_non_ascii_letter,
    "\u{e9}",
    "A non-ASCII letter (é). The rule is ASCII only, so a Unicode letter is refused even though `char::is_alphabetic` accepts it."
);
refuse_vector!(
    v_refuse_semicolon_injection,
    "a;DROP",
    "A statement terminator and a keyword: refused on the semicolon."
);
refuse_vector!(
    v_refuse_dot,
    "a.b",
    "A dot: would name a schema-qualified relation instead of one table."
);
refuse_vector!(
    v_refuse_nul_scalar,
    "a\u{0}b",
    "A NUL scalar in the body: the C-string boundary would truncate the name."
);
refuse_vector!(
    v_refuse_fullwidth_letter,
    "\u{FF41}",
    "A full-width Latin letter (U+FF41), a visual look-alike of `a`, refused because the rule is ASCII only."
);
refuse_vector!(
    v_refuse_digit_then_letter,
    "1a",
    "A digit first, then a letter: the same first-scalar refusal as `9a`, on a different digit."
);
refuse_vector!(
    v_refuse_semicolon_in_body,
    "a;b",
    "A statement terminator inside the body, with no keyword after it."
);
refuse_vector!(
    v_refuse_quote_then_combining_accent,
    "q\"\u{301}",
    "A double quote followed by a combining accent (U+0301) and nothing else. The accent is its own scalar, so the quote is still refused."
);
