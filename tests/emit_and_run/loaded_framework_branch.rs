//! A class-body branch on a framework constant the app loads
//! (`Object.const_defined?(:ActiveModel)`): the branch Ruby takes is the body.

use super::loaded_framework_branch_app::{SCRIPT, app};

#[test]
fn a_branch_on_a_loaded_framework_is_the_body_ruby_takes() {
    let run = app().run_ruby(SCRIPT);
    run.assert_passes();
    assert!(run.stdout.contains("probe passed"), "{}", run.stdout);
}

/// A constant no framework of the app defines keeps the branch a load-time conditional, refused as before.
#[test]
fn a_branch_on_another_constant_stays_refused() {
    let source = "module Describing\nend\n\nclass ShelfItem\n  if Object.const_defined?(:SomeGem)\n    extend Describing\n  else\n    def label\n      \"plain\"\n    end\n  end\nend\n";
    let err = roundhouse::ingest::ingest_library_classes(source.as_bytes(), "shelf_item.rb").err().map(|e| e.to_string()).unwrap_or_default();
    assert!(err.contains("load-time conditional definition"), "{err}");
}
