//! Integration tests for listing config files across tiers.

mod common;

use common::TempRoot;
use sd_conf::{conf_files_list, Config, SearchPaths};

#[test]
fn lists_each_name_once_sorted_and_only_with_the_suffix() {
    let root = TempRoot::new("files-list");
    root.write("usr/lib/foo/b.rule", "[R]\nk=usr\n");
    root.write("usr/lib/foo/a.rule", "[R]\nk=usr\n");
    root.write("usr/lib/foo/README", "not a rule\n");
    root.write("usr/lib/foo/.hidden.rule", "[R]\nk=usr\n");
    root.write("etc/foo/b.rule", "[R]\nk=etc\n");
    root.write("etc/foo/c.rule", "[R]\nk=etc\n");
    root.write("etc/foo/b.rule.d/10-more.conf", "[R]\nother=1\n");

    let paths = SearchPaths::standard_with_root("foo", root.path());
    assert_eq!(
        conf_files_list(".rule", &paths),
        ["a.rule", "b.rule", "c.rule"]
    );

    let b = Config::load("b.rule", &paths).expect("load");
    assert_eq!(b.get("R", "k"), Some("etc"));
    assert_eq!(b.get("R", "other"), Some("1"));
}

#[test]
fn an_empty_file_or_dev_null_symlink_masks_the_name() {
    let root = TempRoot::new("files-mask");
    root.write("usr/lib/foo/empty.rule", "[R]\nk=usr\n");
    root.write("usr/lib/foo/null.rule", "[R]\nk=usr\n");
    root.write("usr/lib/foo/kept.rule", "[R]\nk=usr\n");
    root.write("usr/lib/foo/low-empty.rule", "");
    root.write("etc/foo/empty.rule", "");
    root.write("etc/foo/low-empty.rule", "[R]\nk=etc\n");
    std::os::unix::fs::symlink("/dev/null", root.path().join("etc/foo/null.rule"))
        .expect("symlink");

    let paths = SearchPaths::standard_with_root("foo", root.path());
    assert_eq!(
        conf_files_list(".rule", &paths),
        ["kept.rule", "low-empty.rule"]
    );
}

#[test]
fn a_directory_or_dangling_symlink_does_not_mask_the_name() {
    let root = TempRoot::new("files-skip");
    root.write("usr/lib/foo/dir.rule", "[R]\nk=usr\n");
    root.write("usr/lib/foo/dangling.rule", "[R]\nk=usr\n");
    root.write("etc/foo/dir.rule/inside", "");
    root.write("etc/foo/only-dir.rule/inside", "");
    std::os::unix::fs::symlink("/nonexistent", root.path().join("etc/foo/dangling.rule"))
        .expect("symlink");

    let paths = SearchPaths::standard_with_root("foo", root.path());
    assert_eq!(
        conf_files_list(".rule", &paths),
        ["dangling.rule", "dir.rule"]
    );
}

#[test]
fn missing_directories_list_nothing() {
    let root = TempRoot::new("files-missing");
    let paths = SearchPaths::standard_with_root("foo", root.path());
    assert!(conf_files_list(".rule", &paths).is_empty());
}
