//! `alias` of a method an earlier `delegate` of the same body defines: the
//! alias is a forwarder of its own to the same method.

use super::alias_delegated_method_app::{SCRIPT, app};

#[test]
fn an_alias_of_a_delegated_method_forwards_as_ruby_does() {
    let run = app().run_ruby(SCRIPT);
    run.assert_passes();
    assert!(run.stdout.contains("probe passed"), "{}", run.stdout);
}
