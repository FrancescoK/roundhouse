//! `Time#to_fs` with no format, `:default` and `:rfc822`, run in the emitted Ruby app. Answers are ActiveSupport
//! 8.1.4.1's (#2709).

#[path = "support/emit_and_run.rs"]
mod emit_and_run;

#[test]
fn a_bare_to_fs_and_rfc822_answer_as_active_support_does() {
    emit_and_run::real_blog()
        .edit(
            "app/models/article.rb",
            "  validates :title, presence: true",
            "  def self.fz_bare(a0)\n    Time.at(a0).utc.to_fs\n  end\n\n  def self.fz_default(a0)\n    Time.at(a0).utc.to_fs(:default)\n  end\n\n  def self.fz_rfc822(a0)\n    Time.at(a0).utc.to_fs(:rfc822)\n  end\n\n  validates :title, presence: true",
        )
        .run_ruby(
            r#"
got = [Article.fz_bare(0), Article.fz_default(0), Article.fz_rfc822(0)]
want = ["1970-01-01 00:00:00 UTC", "1970-01-01 00:00:00 UTC", "Thu, 01 Jan 1970 00:00:00 +0000"]
raise "got #{got.inspect}, want #{want.inspect}" unless got == want
puts "to_fs passed"
"#,
        )
        .assert_passes();
}
