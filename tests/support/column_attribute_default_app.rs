//! The app behind the column attribute default contract: `attribute :column,
//! default: v` over a table column, on a model and on its STI subclass. The
//! probe's answers are ActiveRecord 8.1.4.1's for the same models and schema.
//! Shared by the Ruby lane (emit_and_run) and the Spinel lane (spinel_toolchain).

use super::emit_and_run;

pub const SCRIPT: &str = "Probe.run\nputs \"probe passed\"\n";

pub fn app() -> emit_and_run::Overlay {
    emit_and_run::empty_app()
        .write("app/models/application_record.rb", "class ApplicationRecord < ActiveRecord::Base\n  self.abstract_class = true\nend\n")
        .write("app/models/widget.rb", r##"class Widget < ApplicationRecord
  attribute :title, default: -> { seed_values[:title] }
  attribute :kind, :string, default: "plain"

  def self.seed_values
    { title: "Untitled" }
  end
end
"##)
        .write("app/models/featured_widget.rb", r##"class FeaturedWidget < Widget
  attribute :title, default: -> { featured_defaults[:title] }
  attribute :note, default: "featured note"

  def self.featured_defaults
    { title: "Featured" }
  end
end
"##)
        .write("app/models/probe.rb", r##"module Probe
  def self.check(label, ok)
    raise "#{label} differs from Rails" unless ok
  end

  def self.run
    plain = Widget.new
    check("model default", plain.title == "Untitled" && plain.kind == "plain" && plain.note == "")
    check("given wins", Widget.new(title: "Given").title == "Given" && Widget.new("title" => "Str").title == "Str")
    featured = FeaturedWidget.new
    check("subclass default", featured.title == "Featured" && featured.note == "featured note" && featured.kind == "plain")
    check("subclass given wins", FeaturedWidget.new(title: "Mine").title == "Mine")
    check("subclass type", featured.type == "FeaturedWidget")
    saved = FeaturedWidget.create!
    check("saved default", FeaturedWidget.find(saved.id).title == "Featured" && Widget.find(saved.id).is_a?(FeaturedWidget))
    stored = FeaturedWidget.create!(title: "Stored")
    check("read back keeps the row", FeaturedWidget.find(stored.id).title == "Stored" && Widget.find(stored.id).title == "Stored")
    check("base untouched", Widget.new.note == "" && Widget.new.title == "Untitled")
  end
end
"##)
        .write("db/schema.rb", r#"ActiveRecord::Schema.define do
  create_table "widgets", force: :cascade do |t|
    t.string "title", default: "", null: false
    t.string "kind"
    t.string "note", default: "", null: false
    t.string "type"
  end
end
"#)
}
