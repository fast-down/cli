//! Free-space probing.

use std::{io, path::Path};

/// Check whether `required` bytes are available on the volume holding `target`.
///
/// Returns `Ok(None)` when there is room, or `Ok(Some(shortfall))` with the
/// number of bytes still missing. A path with no existing ancestor is reported
/// as [`io::ErrorKind::NotFound`].
///
/// # Errors
/// Propagates the underlying filesystem error when no ancestor of `target`
/// could be queried.
pub fn shortfall(target: &Path, required: u64) -> io::Result<Option<u64>> {
    let mut current = target;
    loop {
        if let Ok(free) = fs4::available_space(current) {
            return Ok(required.checked_sub(free));
        }
        match current.parent() {
            Some(parent) => current = parent,
            None => {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    "no ancestor directory could be probed for free space",
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tiny_request_fits_on_any_volume() {
        let dir = std::env::temp_dir();
        assert_eq!(shortfall(&dir, 1).unwrap(), None);
    }

    #[test]
    fn an_impossible_request_reports_a_shortfall() {
        let dir = std::env::temp_dir();
        // Larger than any realistic volume's free space.
        let huge = u64::MAX / 2;
        let shortfall = shortfall(&dir, huge).unwrap().expect("a shortfall");
        assert!(
            shortfall < huge && shortfall > 0,
            "the shortfall must be `required - free`, got {shortfall}"
        );
    }

    #[test]
    fn a_nonexistent_relative_path_still_resolves_a_volume() {
        // `available_space` walks up to `/` (or the drive root), so even a path
        // deep in a missing tree resolves here.
        let path = Path::new("./does-not-exist/nested/file.bin");
        assert_eq!(shortfall(path, 1).unwrap(), None);
    }
}
