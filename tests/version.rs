//! One version everywhere: the manifests, the lock files and the changelog name the same one.

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|err| panic!("{path}: {err}")).replace("\r\n", "\n")
}

#[test]
fn the_manifests_and_lock_files_name_the_same_version() {
    assert!(read("Cargo.lock").contains(&format!("name = \"simulacra\"\nversion = \"{VERSION}\"")), "Cargo.lock");
    let named = format!("\"version\": \"{VERSION}\"");
    assert!(read("docs/package.json").contains(&named), "docs/package.json");
    let lock = read("docs/package-lock.json");
    assert_eq!(lock.lines().take(12).filter(|line| line.contains(&named)).count(), 2, "docs/package-lock.json");
}

#[test]
fn the_changelog_starts_with_this_version() {
    let changelog = read("CHANGELOG.md");
    let first = changelog.lines().find(|line| line.starts_with("## [") && !line.starts_with("## [Unreleased]")).expect("a release");
    assert!(first.starts_with(&format!("## [{VERSION}]")), "{first}");
}

#[test]
fn the_guide_says_what_is_new_in_this_version() {
    let page = read("docs/content/docs/whats-new.mdx");
    assert!(page.contains(&format!("What's new in {VERSION}")), "docs/content/docs/whats-new.mdx");
}

#[test]
fn the_readme_links_to_the_newest_version_not_a_numbered_one() {
    let readme = read("README.md");
    assert!(readme.contains("releases/latest/download/") && !readme.contains("releases/download/v"));
}
