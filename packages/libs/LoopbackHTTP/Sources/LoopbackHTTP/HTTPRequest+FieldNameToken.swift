// HTTPRequest+FieldNameToken.swift
//
// The field-name rule: an HTTP field name is an RFC 9110 token.

extension HTTPRequest {
    /// True when `name` is a token: one or more tchar scalars (RFC 9110 §5.1, §5.6.2).
    /// An empty name, SP or HTAB, and any scalar outside ASCII are not tchar. This is the
    /// zone's one tchar rule; it is public so other kits use it instead of a copy.
    public static func isFieldNameToken<S: Collection>(_ name: S) -> Bool where S.Element == Unicode.Scalar {
        !name.isEmpty && name.allSatisfy(isTchar)
    }

    /// tchar: ASCII ALPHA, DIGIT, or one of ! # $ % & ' * + - . ^ _ ` | ~.
    private static func isTchar(_ scalar: Unicode.Scalar) -> Bool {
        switch scalar {
        case "a"..."z", "A"..."Z", "0"..."9",
             "!", "#", "$", "%", "&", "'", "*", "+", "-", ".", "^", "_", "`", "|", "~":
            return true
        default:
            return false
        }
    }
}
