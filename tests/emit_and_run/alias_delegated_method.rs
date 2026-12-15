//! `alias` of a method an earlier `delegate` of the same body defines: the
//! alias is a forwarder of its own to the same method.

use super::alias_delegated_method_app::{SCRIPT, app};

#[test]
fn an_alias_of_a_delegated_method_forwards_as_ruby_does() {
    let run = app().run_ruby(SCRIPT);
    run.assert_passes();
    assert!(run.stdout.contains("probe passed"), "{}", run.stdout);
}

/// An alias the body makes private (`private :hidden_size`): the forwarder `delegate` expands is public, so the alias
/// stays refused rather than emitted public.
#[test]
fn a_private_alias_of_a_delegated_method_stays_refused() {
    let (_, errors) = app()
        .write(
            "app/models/vault.rb",
            "class Vault\n  delegate :size, to: :items\n  alias hidden_size size\n  private :hidden_size\n\n  attr_reader :items\n\n  def initialize(items)\n    @items = items\n  end\nend\n",
        )
        .emit(roundhouse::project::BuildTarget::Ruby);
    assert!(errors.iter().any(|e| e.contains("alias names a method this body has not defined")), "{errors:#?}");
}
