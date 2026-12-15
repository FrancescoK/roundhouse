//! `@@x = …` beside a `class_attribute` of names and literal options: the
//! class compiles, its class variable and its attributes answer as Ruby's.

use super::class_variable_beside_class_attribute_app::{SCRIPT, app};

#[test]
fn a_class_variable_beside_a_class_attribute_runs_as_ruby_does() {
    let run = app().run_ruby(SCRIPT);
    run.assert_passes();
    assert!(run.stdout.contains("probe passed"), "{}", run.stdout);
}

/// A `default:` is read where it stands, so it keeps the body's order and the class stays refused.
#[test]
fn a_class_attribute_default_beside_a_class_variable_stays_refused() {
    let (_, errors) = app()
        .write(
            "app/models/locker.rb",
            "class Locker\n  @@count = 0\n\n  class_attribute :limit, default: 3\nend\n",
        )
        .emit(roundhouse::project::BuildTarget::Spinel);
    assert!(errors.iter().any(|e| e.contains("requires source ordering")), "{errors:#?}");
}
