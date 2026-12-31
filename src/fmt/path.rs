//! Path rendering for display.

use std::path::Path;

/// Render a path for display, stripping the Windows verbatim (`\\?\`) prefix
/// that canonicalization introduces but users do not want to read.
#[must_use]
pub fn path(path: &Path) -> String {
    let text = path.to_string_lossy();
    #[cfg(windows)]
    {
        if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
            return format!(r"\\{rest}");
        }
        if let Some(rest) = text.strip_prefix(r"\\?\") {
            return rest.to_string();
        }
    }
    text.into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn verbatim_prefix_is_stripped_for_display() {
        assert_eq!(
            path(Path::new(r"\\?\C:\downloads\a.bin")),
            r"C:\downloads\a.bin"
        );
        assert_eq!(
            path(Path::new(r"\\?\UNC\server\share\a.bin")),
            r"\\server\share\a.bin"
        );
        assert_eq!(
            path(Path::new(r"C:\downloads\a.bin")),
            r"C:\downloads\a.bin"
        );
    }
}
