//! `EMPTY = "" unless defined?(EMPTY)` in a module body with no method of
//! its own (phony's `Phony`): the write, as Ruby runs it the first time,
//! so the module and its constant exist for the class nested in it and for
//! the app. Plain Ruby answers `""` for both reads.

use super::module_conditional_constant_app::{SCRIPT, app};

#[test]
fn a_conditional_constant_defines_its_module() {
    let run = app().run_ruby(SCRIPT);
    run.assert_passes();
    assert!(run.stdout.contains("probe passed"), "{}", run.stdout);
}

/// Two conditional writes of one constant in reopenings: only the first loaded counts, an order the reopenings here do
/// not carry, so the constant stays reported rather than taking either value.
#[test]
fn two_conditional_writes_of_one_constant_stay_reported() {
    let (_, errors) = app()
        .write(
            "app/models/kit.rb",
            "module Kit\n  LIMIT = 3 unless defined?(LIMIT)\nend\n\nmodule Kit\n  LIMIT = 9 unless defined?(LIMIT)\nend\n",
        )
        .write("app/models/kit_user.rb", "class KitUser\n  def self.limit\n    Kit::LIMIT\n  end\nend\n")
        .emit(roundhouse::project::BuildTarget::Ruby);
    assert!(errors.iter().any(|e| e.contains("Kit::LIMIT")), "{errors:?}");
}
