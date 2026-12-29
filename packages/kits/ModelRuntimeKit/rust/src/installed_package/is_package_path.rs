/// A package-relative path: `/`-separated, no empty, `.` or `..` component (so
/// no leading `/`), no `\`, no NUL.
pub fn is_package_path(path: &str) -> bool {
    !path.is_empty() && !path.contains('\\') && !path.contains('\0')
        && path.split('/').all(|part| !part.is_empty() && part != "." && part != "..")
}
