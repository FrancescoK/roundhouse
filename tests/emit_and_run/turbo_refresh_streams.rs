use super::emit_and_run;

/// An app that keeps its pages live with Turbo refreshes, the way an
/// auction house does (`Broadcasts.refresh(*streamables)` over
/// `Turbo::StreamsChannel.broadcast_refresh_to`), and the fixture idiom
/// such an app's tests rely on.
///
/// - `<%= 2.days.ago.to_fs(:db) %>` in a fixture is grounded like the
///   same call in a test body. It was left as `to_fs`, which no runtime
///   defines, and every test that loaded the fixtures raised.
/// - `turbo_refresh_method_tag` / `turbo_refresh_scroll_tag` write the
///   `<meta>` elements turbo-rails writes. Unlowered, every page the
///   layout wraps raised.
/// - `turbo_stream_from` names a stream from a constant Symbol and from
///   a record known only by its type (`Article.first`), not its name.
///   Both used to stay unlowered calls.
/// - `broadcast_refresh_to(*streamables)` with the streamables in a
///   variable builds the name at run time, by the same rule the page
///   used, and sends turbo-rails' `<turbo-stream action="refresh">`.
/// - `capture_turbo_stream_broadcasts` answers elements whose
///   `["action"]` is the attribute, and takes no block, as in turbo-rails.
#[test]
fn turbo_refreshes_reach_the_streams_their_pages_subscribe_to() {
    turbo_refresh_app().run_test(TEST).assert_passes();
}

/// The same, compiled by Spinel: the harness's turbo helpers and the
/// runtime's `stream_name_from` over a mixed Array of records and Symbols.
#[test]
#[ignore = "requires the Spinel toolchain"]
fn turbo_refreshes_reach_the_streams_their_pages_subscribe_to_on_spinel() {
    turbo_refresh_app().run_spin_test(TEST).assert_passes();
}

const TEST: &str = "test/controllers/live_updates_controller_test.rb";

fn turbo_refresh_app() -> emit_and_run::Overlay {
    emit_and_run::real_blog()
        .edit(
            "test/fixtures/articles.yml",
            "  title: Getting Started with Rails\n",
            "  title: Getting Started with Rails\n  created_at: <%= 2.days.ago.to_fs(:db) %>\n",
        )
        .edit(
            "app/views/layouts/application.html.erb",
            "    <%= csp_meta_tag %>\n",
            "    <%= csp_meta_tag %>\n    <%= turbo_refresh_method_tag :morph %>\n    <%= turbo_refresh_scroll_tag :preserve %>\n",
        )
        .edit(
            "app/views/articles/index.html.erb",
            "<%= turbo_stream_from \"articles\" %>\n",
            "<%= turbo_stream_from \"articles\" %>\n<%= turbo_stream_from LiveUpdates::INDEX %>\n<%= turbo_stream_from Article.first, :comments %>\n",
        )
        .write(
            "app/models/live_updates.rb",
            r#"module LiveUpdates
  INDEX = :articles_index

  extend self

  def article_changed(article)
    refresh article, :comments
    [ [ INDEX ] ].each { |streamables| refresh(*streamables) }
  end

  private
    def refresh(*streamables)
      Turbo::StreamsChannel.broadcast_refresh_to(*streamables)
    end
end
"#,
        )
        .write(
            "test/controllers/live_updates_controller_test.rb",
            r##"require "test_helper"

class LiveUpdatesControllerTest < ActionDispatch::IntegrationTest
  include Turbo::Streams::StreamName

  test "a fixture time formatted with to_fs(:db) loads as that time" do
    assert articles(:one).created_at < 1.day.ago
    assert articles(:one).created_at > 3.days.ago
  end

  test "a refresh goes to the stream its streamables name" do
    article = articles(:one)
    broadcasts = capture_turbo_stream_broadcasts([ article, :comments ]) { LiveUpdates.article_changed(article) }
    assert_equal [ "refresh" ], broadcasts.map { |stream| stream["action"] }
    assert_nil broadcasts.first["target"]
    assert_equal [ "refresh" ], capture_turbo_stream_broadcasts(:articles_index).map { |stream| stream["action"] }
    assert_equal "#{article.to_gid_param}:comments", stream_name_from([ article, :comments ])
  end

  test "the page subscribes to those streams and asks for morphing refreshes" do
    get articles_url
    assert_select "meta[name='turbo-refresh-method'][content='morph']"
    assert_select "meta[name='turbo-refresh-scroll'][content='preserve']"
    assert_select "turbo-cable-stream-source[signed-stream-name='#{signed_stream_name(:articles_index)}']"
    assert_select "turbo-cable-stream-source[signed-stream-name='#{signed_stream_name([ Article.first, :comments ])}']"
  end
end
"##,
        )
}
