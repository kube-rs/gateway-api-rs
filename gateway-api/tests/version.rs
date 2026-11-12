//! The Gateway API version named in the docs matches the one the bindings are
//! generated from, `GATEWAY_API_VERSION` in the Makefile.

const MAKEFILE: &str = include_str!("../../Makefile");
const README: &str = include_str!("../../README.md");
const LIB_RS: &str = include_str!("../src/lib.rs");

fn gateway_api_version() -> &'static str {
    MAKEFILE
        .lines()
        .find_map(|line| line.strip_prefix("GATEWAY_API_VERSION ?="))
        .expect("Makefile sets GATEWAY_API_VERSION")
        .trim()
}

fn assert_names_version(file: &str, contents: &str) {
    let version = gateway_api_version();
    for expected in [
        format!("[{version}][gwv]"),
        format!("[gwv]: https://github.com/kubernetes-sigs/gateway-api/releases/tag/{version}"),
    ] {
        assert!(
            contents.contains(&expected),
            "{file} should contain `{expected}` to match GATEWAY_API_VERSION in the Makefile"
        );
    }
}

#[test]
fn readme_matches_makefile() {
    assert_names_version("README.md", README);
}

#[test]
fn crate_doc_matches_makefile() {
    assert_names_version("gateway-api/src/lib.rs", LIB_RS);
}
