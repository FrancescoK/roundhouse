//! The Spinel lane of `emit_and_run::class_variable_beside_class_attribute`.

use super::class_variable_beside_class_attribute_app::{SCRIPT, app};

#[test]
#[ignore = "requires the Spinel toolchain, run in its CI lane"]
fn a_class_variable_beside_a_class_attribute_runs_natively() {
    app().run_spinel_with_db(SCRIPT).assert_passes();
}
