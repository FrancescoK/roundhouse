//! The app behind the column attribute default contract: `attribute :column,
//! default: v` over a table column, on a model and on its STI subclass. The
//! probe's answers are ActiveRecord 8.1.4.1's for the same models and schema.
//! Shared by the Ruby lane (emit_and_run) and the Spinel lane (spinel_toolchain).

use super::emit_and_run;

pub const SCRIPT: &str = "Probe.run\nputs \"probe passed\"\n";

pub fn app() -> emit_and_run::Overlay {
    emit_and_run::empty_app()
        .write("app/models/application_record.rb", "class ApplicationRecord < ActiveRecord::Base\n  self.abstract_class = true\nend\n")
        .write("app/models/label.rb", r##"class Label < ApplicationRecord
  attribute :title, default: -> { initial_values[:title] }
  attribute :kind, :string, default: "plain"

  def self.initial_values
    { title: "Untitled" }
  end
end
"##)
        .write("app/models/report_label.rb", r##"class ReportLabel < Label
  attribute :title, default: -> { report_defaults[:title] }
  attribute :note, default: "report note"

  def self.report_defaults
    { title: "Report" }
  end
end
"##)
        .write("app/models/probe.rb", r##"module Probe
  def self.check(label, ok)
    raise "#{label} differs from Rails" unless ok
  end

  def self.run
    plain = Label.new
    check("model default", plain.title == "Untitled" && plain.kind == "plain" && plain.note == "")
    check("given wins", Label.new(title: "Given").title == "Given" && Label.new("title" => "Str").title == "Str")
    report = ReportLabel.new
    check("subclass default", report.title == "Report" && report.note == "report note" && report.kind == "plain")
    check("subclass given wins", ReportLabel.new(title: "Mine").title == "Mine")
    check("subclass type", report.type == "ReportLabel")
    saved = ReportLabel.create!
    check("saved default", ReportLabel.find(saved.id).title == "Report" && Label.find(saved.id).is_a?(ReportLabel))
    stored = ReportLabel.create!(title: "Stored")
    check("read back keeps the row", ReportLabel.find(stored.id).title == "Stored" && Label.find(stored.id).title == "Stored")
    check("base untouched", Label.new.note == "" && Label.new.title == "Untitled")
  end
end
"##)
        .write("db/schema.rb", r#"ActiveRecord::Schema.define do
  create_table "labels", force: :cascade do |t|
    t.string "title", default: "", null: false
    t.string "kind"
    t.string "note", default: "", null: false
    t.string "type"
  end
end
"#)
}
