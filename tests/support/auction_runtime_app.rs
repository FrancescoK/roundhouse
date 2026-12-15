//! The app behind the auction-rails runtime contract: model-level behaviour
//! auction-rails relies on, each answer ActiveRecord 8.1's for the same
//! models and schema. Shared by the Ruby lane (emit_and_run).
//!
//! - `attribute :placed_at, :datetime, default: -> { Time.current }` over a
//!   NOT NULL datetime column: a new record starts at the clock, a given
//!   value wins, a loaded row keeps what it holds.
//! - `enum :visibility, {...}, validate: true` (Rails 7.1): an unknown value
//!   makes the record invalid instead of raising ArgumentError.
//! - `update_all(["credits = credits - ?", n])`, the Array form.
//! - A model's own `update!(winner: w)` over a belongs_to, w nil or a record,
//!   a local or a method call (bound once).
//! - `validate: true` over a mapping whose stored values are not its labels.
//! - `Rails.logger.level` read, set by name, and restored.

use super::emit_and_run;

pub const SCRIPT: &str = "Probe.run\nputs \"probe passed\"\n";

pub fn app() -> emit_and_run::Overlay {
    emit_and_run::empty_app()
        .write("app/models/application_record.rb", "class ApplicationRecord < ActiveRecord::Base\n  self.abstract_class = true\nend\n")
        .write("app/models/user.rb", "class User < ApplicationRecord\nend\n")
        .write("app/models/lot.rb", r##"class Lot < ApplicationRecord
  belongs_to :winner, class_name: "User", optional: true
  attribute :placed_at, :datetime, default: -> { Time.current }
  enum :visibility, { public: "public", private: "private" }, prefix: true, default: :public, validate: true
  enum :grade, { high: "H", low: "L" }, validate: true

  def close(user)
    update!(state: "closed", winner: user)
  end

  def close_to_best
    update!(state: "closed", winner: best_bidder)
  end

  def best_bidder
    User.where("credits > ?", 1000).first
  end
end
"##)
        .write("app/models/probe.rb", r##"module Probe
  def self.check(label, ok)
    raise "#{label} differs from Rails" unless ok
  end

  def self.run
    before = Time.current
    lot = Lot.new
    check("temporal default", !lot.placed_at.nil? && lot.placed_at >= before - 1)
    given = Time.utc(2020, 1, 2, 3, 4, 5)
    check("given wins", Lot.new(placed_at: given).placed_at.to_i == given.to_i)
    saved = Lot.create!(placed_at: given)
    check("read back keeps the row", Lot.find(saved.id).placed_at.to_i == given.to_i)

    check("enum known value valid", Lot.new(visibility: "private").valid?)
    bad = Lot.new(visibility: "secret")
    check("enum unknown value invalid", !bad.valid? && bad.errors[:visibility].include?("is not included in the list"))

    check("enum stored value valid", Lot.new(grade: "high").valid? && Lot.new(grade: "high").grade == "high")
    check("enum unknown beside stored values", !Lot.new(grade: "medium").valid?)

    alice = User.create!(credits: 50)
    User.where(id: alice.id).update_all(["credits = credits - ?", 20])
    check("update_all array form", User.find(alice.id).credits == 30)

    unsold = Lot.create!
    unsold.close(nil)
    check("update! nil belongs_to", Lot.find(unsold.id).winner_id.nil? && Lot.find(unsold.id).state == "closed")
    sold = Lot.create!
    sold.close(alice)
    check("update! belongs_to record", Lot.find(sold.id).winner_id == alice.id)

    nobody = Lot.create!
    nobody.close_to_best
    check("update! nil from a method call", Lot.find(nobody.id).winner_id.nil?)
    rich = User.create!(credits: 5000)
    best = Lot.create!
    best.close_to_best
    check("update! record from a method call", Lot.find(best.id).winner_id == rich.id)

    level = Rails.logger.level
    Rails.logger.level = :warn
    check("logger level by name", Rails.logger.level == 2)
    Rails.logger.level = level
    check("logger level restored", Rails.logger.level == level)
  end
end
"##)
        .write("db/schema.rb", r#"ActiveRecord::Schema.define do
  create_table "users", force: :cascade do |t|
    t.integer "credits", default: 0, null: false
  end

  create_table "lots", force: :cascade do |t|
    t.integer "winner_id"
    t.string "state", default: "open", null: false
    t.string "visibility", default: "public", null: false
    t.string "grade", default: "H", null: false
    t.datetime "placed_at", null: false
  end
end
"#)
}
