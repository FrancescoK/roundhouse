//! The app behind the column dirty affix contract: `<col>_change`,
//! `<col>_in_database`, `saved_change_to_<col>` and `<col>_before_last_save`,
//! one of them as a callback's `if:`, and a concern naming them where no
//! model body does. The probe's answers are ActiveRecord
//! 8.1.4.1's for the same model. Shared by the Ruby lane (emit_and_run) and the
//! Spinel lane (spinel_toolchain).

use super::emit_and_run;

pub const SCRIPT: &str = "Probe.run\nputs \"probe passed\"\n";

pub fn app() -> emit_and_run::Overlay {
    emit_and_run::empty_app()
        .write("app/models/application_record.rb", "class ApplicationRecord < ActiveRecord::Base\n  self.abstract_class = true\nend\n")
        .write("app/models/concerns/trackable.rb", r##"module Trackable
  extend ActiveSupport::Concern

  def size_history
    [size_change, size_in_database, saved_change_to_size, size_before_last_save]
  end
end
"##)
        .write("app/models/gadget.rb", r##"class Gadget < ApplicationRecord
  include Trackable
  after_save :note_rename, if: :saved_change_to_name

  def renamed
    @renamed
  end

  def note_rename
    @renamed = saved_change_to_name
  end

  def pending_name
    [name_change, name_in_database]
  end

  def last_name_save
    [saved_change_to_name, name_before_last_save]
  end
end
"##)
        .write("app/models/probe.rb", r##"module Probe
  def self.check(label, ok)
    raise "#{label} differs from Rails" unless ok
  end

  def self.run
    g = Gadget.create!(name: "a")
    check("saved change on create", g.last_name_save == [[nil, "a"], nil] && g.renamed == [nil, "a"])
    check("nothing pending", g.pending_name == [nil, "a"])
    g.name = "b"
    check("pending pair", g.pending_name == [["a", "b"], "a"])
    g.save!
    check("after rename", g.last_name_save == [["a", "b"], "a"] && g.renamed == ["a", "b"])
    g.size = 3
    check("concern-only pending", g.size_history == [[nil, 3], nil, nil, nil])
    g.save!
    check("a save that left it alone", g.last_name_save == [nil, "b"] && g.renamed == ["a", "b"])
    check("concern-only saved", g.size_history == [nil, 3, [nil, 3], nil])
    g.name = "c"
    check("before last save is the saved value", g.last_name_save == [nil, "b"])
  end
end
"##)
        .write("db/schema.rb", r#"ActiveRecord::Schema.define do
  create_table "gadgets", force: :cascade do |t|
    t.string "name"
    t.integer "size"
  end
end
"#)
}
