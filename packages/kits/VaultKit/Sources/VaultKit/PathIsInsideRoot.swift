import MootProductIdentity

/// Whether `path` is `root` itself or starts with `root + "/"`.
///
/// Both are compared per Unicode scalar. When the
/// first field below `root` starts with a combining mark (U+0301), the mark
/// and the `/` before it form one `Character`, so `String.hasPrefix` refuses
/// a path that is inside `root`.
func pathIsInsideRoot(_ path: String, root: String) -> Bool {
    path.unicodeScalars.elementsEqual(root.unicodeScalars)
        || MootProductIdentity.hasUnicodeScalarPrefix(path, root + "/")
}
