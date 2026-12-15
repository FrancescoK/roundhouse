//! An association name as a condition key on the finders that #2733 found
//! still writing it as a column: `find_or_initialize_by` on a has_many
//! relation, and `find_by` / `find_or_initialize_by` in a scope body.
//! Rails 8.1.4.1 maps each to the foreign key, as `where(act: act)` and
//! `Score.find_by(act: act)` already are here.

#[path = "support/emit_and_run.rs"]
mod emit_and_run;

const TABLES: &str = "create_table \"acts\", force: :cascade do |t|\n    t.string \"name\"\n  end\n\n  create_table \"scores\", force: :cascade do |t|\n    t.integer \"article_id\", null: false\n    t.integer \"act_id\", null: false\n    t.integer \"points\"\n  end\n\n  create_table \"articles\", force: :cascade do |t|";

fn app() -> emit_and_run::Overlay {
    emit_and_run::real_blog()
        .edit("db/schema.rb", "create_table \"articles\", force: :cascade do |t|", TABLES)
        .edit(
            "app/models/article.rb",
            "  validates :title, presence: true",
            "  has_many :scores\n\n  def draft_for(act)\n    scores.find_or_initialize_by(act: act)\n  end\n\n  validates :title, presence: true",
        )
        .write("app/models/act.rb", "class Act < ApplicationRecord\nend\n")
        .write(
            "app/models/score.rb",
            "class Score < ApplicationRecord\n  belongs_to :article\n  belongs_to :act\n\n  scope :one_act, ->(act) { find_by(act: act) }\n  scope :draft_act, ->(act) { find_or_initialize_by(act: act, points: 7) }\nend\n",
        )
}

const SETUP: &str = r#"
Score.delete_all
Article.delete_all
Act.delete_all
room = Article.create!(title: "Room", body: "Long enough body")
a1 = Act.create!(name: "a1")
a2 = Act.create!(name: "a2")
s1 = Score.create!(article: room, act: a1, points: 3)
"#;

/// `scores.find_or_initialize_by(act: act)` on a has_many relation finds
/// the owner's score for that act, or builds one keyed to both whose
/// `act` is the record given, as Rails' build assigns the association.
#[test]
fn a_has_many_find_or_initialize_by_reads_an_association_key() {
    app()
        .run_ruby(&format!(
            "{SETUP}{}",
            r#"
found = room.draft_for(a1)
raise "found: #{found.inspect}" unless found.id == s1.id && found.persisted?
built = room.draft_for(a2)
raise "built: #{built.inspect}" unless !built.persisted? && built.article_id == room.id && built.act_id == a2.id && built.act == a2
puts "has_many find_or_initialize_by"
"#
        ))
        .assert_passes();
}

/// `find_by(act: act)` in a scope body finds the score for that act.
#[test]
fn a_scopes_find_by_reads_an_association_key() {
    app()
        .run_ruby(&format!(
            "{SETUP}{}",
            r#"
one = Score.one_act(a1)
raise "one_act: #{one.inspect}" unless one.is_a?(Score) && one.id == s1.id
puts "scope find_by"
"#
        ))
        .assert_passes();
}

/// `find_or_initialize_by(act: act, points: 7)` in a scope body builds a
/// score keyed to the act, its `act` the record given, when none
/// matches both conditions.
#[test]
fn a_scopes_find_or_initialize_by_reads_an_association_key() {
    app()
        .run_ruby(&format!(
            "{SETUP}{}",
            r#"
b = Score.draft_act(a2)
raise "draft_act: #{b.inspect}" unless b.is_a?(Score) && !b.persisted? && b.act_id == a2.id && b.points == 7 && b.act == a2
puts "scope find_or_initialize_by"
"#
        ))
        .assert_passes();
}
