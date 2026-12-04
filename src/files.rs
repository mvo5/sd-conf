//! List the config files of a [`SearchPaths`].
//!
//! Mirrors the semantics of systemd's `conf_files_list_strv` with
//! `CONF_FILES_REGULAR | CONF_FILES_FILTER_MASKED | CONF_FILES_BASENAME`
//! (src/basic/conf-files.c).

use crate::paths::SearchPaths;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Return the names of the files in `paths` that end in `suffix`, sorted
/// by name. Pass a name to [`crate::Config::load`] to read the file with
/// its drop-ins.
///
/// A name that is in several directories is listed once. When the file
/// in the directory with the highest priority is empty or a symlink to
/// `/dev/null`, the name is masked and not listed at all. Hidden files
/// are not listed.
#[must_use]
pub fn conf_files_list(suffix: &str, paths: &SearchPaths) -> Vec<String> {
    let mut masked_by_name: BTreeMap<String, bool> = BTreeMap::new();
    for dir in &paths.dirs {
        let Ok(rd) = fs::read_dir(dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            if !name.ends_with(suffix) || name.starts_with('.') {
                continue;
            }
            if masked_by_name.contains_key(&name) {
                continue;
            }
            let path = entry.path();
            // Anything else, like a directory or a dangling symlink, is
            // skipped without masking the name, as systemd does.
            let masked = match fs::metadata(&path) {
                Ok(m) if m.is_file() => m.len() == 0,
                Ok(_) if is_dev_null(&path) => true,
                _ => continue,
            };
            masked_by_name.insert(name, masked);
        }
    }
    masked_by_name
        .into_iter()
        .filter_map(|(name, masked)| (!masked).then_some(name))
        .collect()
}

fn is_dev_null(path: &Path) -> bool {
    fs::canonicalize(path).is_ok_and(|p| p == Path::new("/dev/null"))
}
