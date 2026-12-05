//! A probe for the aggregate check of pull requests (canon-0-50-atip-0-7 F10): this test fails on purpose in a pull request that is never merged.

#[test]
fn the_aggregate_probe_fails_on_purpose() {
    assert_eq!(1 + 1, 3, "a failing cargo test: the check `Required checks` must end in failure");
}
