//! ActionMailer's `:smtp` delivery sends a mail as Rails 8.1.4.1 does: EHLO the settings' domain, MAIL FROM the first
//! From address, RCPT TO each of To, Cc and Bcc, then the encoded message, its Bcc left out. The production
//! environment names the delivery and a local SMTP sink records the session. Shared by
//! `emit_and_run::action_mailer_smtp` (ruby) and the Spinel lane.

use super::emit_and_run;

pub fn app() -> emit_and_run::Overlay {
    emit_and_run::real_blog()
        .write(
            "app/mailers/notice_mailer.rb",
            "class NoticeMailer < ApplicationMailer\n  default from: \"Blog Bot <bot@blog.example>\"\n\n  def notice(to)\n    mail(to: to, cc: \"cc@blog.example\", bcc: \"audit@blog.example\", subject: \"Nouvel article \u{e9}\", body: \"Bonjour\\nle monde\")\n  end\nend\n",
        )
        .edit(
            "config/environments/production.rb",
            "  # config.action_mailer.smtp_settings = {",
            "  config.action_mailer.delivery_method = :smtp\n  config.action_mailer.smtp_settings = { address: \"127.0.0.1\", port: Integer(ENV.fetch(\"SMTP_SINK_PORT\")), domain: \"blog.example\" }\n  # config.action_mailer.smtp_settings = {",
        )
}

/// The same app with lobsters' shape of SMTP setup: an initializer assigning `ActionMailer::Base.smtp_settings` under
/// `Rails.env.production?`, over the environment's own settings.
#[allow(dead_code)]
pub fn initializer_app() -> emit_and_run::Overlay {
    app().write(
        "config/initializers/email.rb",
        "if Rails.env.production?\n  ActionMailer::Base.smtp_settings = {\n    address: \"127.0.0.1\",\n    port: Integer(ENV.fetch(\"SMTP_SINK_PORT\")),\n    domain: \"init.example\"\n  }\nend\n",
    )
}

/// The same app with chatwoot's shape: a configure block in an initializer building the settings in a local, a key
/// added under a condition, and the delivery method assigned under conditions.
#[allow(dead_code)]
pub fn configure_block_app() -> emit_and_run::Overlay {
    app().write(
        "config/initializers/mailer.rb",
        "Rails.application.configure do\n  smtp_settings = {\n    address: \"127.0.0.1\",\n    port: Integer(ENV.fetch(\"SMTP_SINK_PORT\"))\n  }\n  smtp_settings[:domain] = \"chat.example\" if ENV[\"SMTP_DOMAIN\"]\n\n  config.action_mailer.delivery_method = :smtp unless Rails.env.test?\n  config.action_mailer.smtp_settings = smtp_settings\n  config.action_mailer.delivery_method = :test if ENV[\"COLLECT\"]\nend\n",
    )
}

#[allow(dead_code)]
pub const SCRIPT: &str = "NoticeMailer.notice(\"ann@blog.example\").deliver_now\nputs \"sent\"\n";

/// What Rails 8.1.4.1 sends the sink for the same mailer, its Date and Message-ID left out.
#[allow(dead_code)]
pub const RAILS_COMMANDS: &[&str] = &[
    "EHLO blog.example",
    "MAIL FROM:<bot@blog.example>",
    "RCPT TO:<ann@blog.example>",
    "RCPT TO:<cc@blog.example>",
    "RCPT TO:<audit@blog.example>",
    "DATA",
    "QUIT",
];
#[allow(dead_code)]
pub const RAILS_MESSAGE: &str = "From: Blog Bot <bot@blog.example>\r\nTo: ann@blog.example\r\nCc: cc@blog.example\r\nSubject: =?UTF-8?Q?Nouvel_article_=C3=A9?=\r\nMIME-Version: 1.0\r\nContent-Type: text/plain;\r\n charset=UTF-8\r\nContent-Transfer-Encoding: 7bit\r\n\r\nBonjour\r\nle monde\r\n";

/// A one-session SMTP sink: answers each command and writes the commands, then the DATA, to `out`.
#[allow(dead_code)]
pub const SINK: &str = r#"require "socket"
server = TCPServer.new("127.0.0.1", Integer(ARGV[0]))
File.write(ARGV[1] + ".ready", "")
c = server.accept
cmds = []
data = +""
c.write "220 sink ESMTP\r\n"
while (line = c.gets)
  cmd = line.chomp
  cmds << cmd
  case cmd
  when /\AEHLO/i then c.write "250-sink\r\n250 SIZE 10000000\r\n"
  when /\AMAIL FROM/i, /\ARCPT TO/i then c.write "250 OK\r\n"
  when /\ADATA/i
    c.write "354 go\r\n"
    while (l = c.gets)
      break if l == ".\r\n"
      data << l
    end
    c.write "250 queued\r\n"
  when /\AQUIT/i then c.write "221 bye\r\n"; break
  else c.write "250 OK\r\n"
  end
end
c.close
File.write(ARGV[1], cmds.join("\n") + "\n\n" + data)
"#;

/// The sink's record split into its commands and its message, the message's Date and Message-ID lines left out.
#[allow(dead_code)]
pub fn read_session(path: &std::path::Path) -> (Vec<String>, String) {
    let text = std::fs::read_to_string(path).expect("the sink recorded a session");
    let (cmds, data) = text.split_once("\n\n").expect("commands, then the message");
    let message = data.split_inclusive("\r\n").filter(|l| !l.starts_with("Date: ") && !l.starts_with("Message-ID: ")).collect();
    (cmds.lines().map(str::to_string).collect(), message)
}

/// A free local port and a running sink on it, recording to `out`.
#[allow(dead_code)]
pub fn start_sink(dir: &std::path::Path) -> (u16, std::path::PathBuf, std::process::Child) {
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let out = dir.join("smtp-session.txt");
    let child = std::process::Command::new("ruby")
        .args(["-e", SINK, &port.to_string(), out.to_str().unwrap()])
        .spawn()
        .expect("spawn the SMTP sink");
    let ready = out.with_extension("txt.ready");
    for _ in 0..100 {
        if ready.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    (port, out, child)
}

/// The same mailer with the production environment's `:file` delivery: the message, then a blank line, under
/// `tmp/mails/<address>` for each distinct recipient, as Mail's FileDelivery writes it.
#[allow(dead_code)]
pub fn file_app() -> emit_and_run::Overlay {
    emit_and_run::real_blog()
        .write(
            "app/mailers/notice_mailer.rb",
            "class NoticeMailer < ApplicationMailer\n  default from: \"Blog Bot <bot@blog.example>\"\n\n  def notice(to)\n    mail(to: to, cc: \"cc@blog.example\", bcc: \"audit@blog.example\", subject: \"Nouvel article \u{e9}\", body: \"Bonjour\\nle monde\")\n  end\nend\n",
        )
        .edit(
            "config/environments/production.rb",
            "  # config.action_mailer.smtp_settings = {",
            "  config.action_mailer.delivery_method = :file\n  # config.action_mailer.smtp_settings = {",
        )
}

#[allow(dead_code)]
pub const FILE_SCRIPT: &str = "require \"fileutils\"\nFileUtils.rm_rf(\"tmp/mails\")\nNoticeMailer.notice(\"ann@blog.example\").deliver_now\nprint Dir.children(\"tmp/mails\").sort.join(\",\") + \"\\n\" + File.read(\"tmp/mails/audit@blog.example\")\n";

/// Mail's own delivery API from a mailer's concern, as forem's `Deliverable` uses it: an after_action chooses the app's
/// delivery class through `message.delivery_method(klass, options)` (a class held in a local), turns the mail's own
/// `perform_deliveries` back on over the class's, or changes `mail.delivery_method.settings` in place. `MailProbe.run`
/// prints [`DELIVERY_CLASS_LINES`], which Rails 8.1.4.1 prints for the same classes (ActionMailer standalone).
pub fn delivery_class_app() -> emit_and_run::Overlay {
    emit_and_run::real_blog()
        .write(
            "app/services/delivery_methods/api.rb",
            "module DeliveryMethods\n  class Api\n    attr_accessor :settings\n\n    def initialize(options = {})\n      self.settings = { tracked: true }.merge(options)\n    end\n\n    def deliver!(mail)\n      puts \"api #{mail.to.join(\",\")} #{mail.subject} #{settings[:tag]} #{settings[:tracked]} #{mail.from.first}\"\n    end\n  end\nend\n",
        )
        .write(
            "app/services/delivery_methods/event.rb",
            "module DeliveryMethods\n  class Event\n    attr_accessor :settings\n\n    def initialize(options = {})\n      self.settings = options\n    end\n\n    def deliver!(mail)\n      puts \"event #{mail.to.first} #{settings[:tag]} #{mail.body}\"\n    end\n  end\nend\n",
        )
        .write(
            "app/mailers/concerns/deliverable.rb",
            "module Deliverable\n  extend ActiveSupport::Concern\n\n  included do\n    before_action :quiet\n    after_action :set_delivery_options\n  end\n\n  def quiet\n    self.perform_deliveries = params[:loud] == true\n  end\n\n  def set_delivery_options\n    return unless @_mail_was_called\n\n    if params[:via]\n      message.perform_deliveries = true\n      klass = params[:via] == \"event\" ? DeliveryMethods::Event : DeliveryMethods::Api\n      message.delivery_method(klass, { tag: params[:via] })\n    else\n      mail.delivery_method.settings.merge!(location: \"tmp/merged\")\n    end\n  end\nend\n",
        )
        .write(
            "app/mailers/note_mailer.rb",
            "class NoteMailer < ApplicationMailer\n  include Deliverable\n\n  def note\n    mail(from: \"from@example.com\", to: \"a@example.com\", subject: \"Hi #{params[:via]}\", body: \"x\")\n  end\n\n  def skipped\n    nil\n  end\nend\n",
        )
        .write(
            "app/models/mail_probe.rb",
            "require \"fileutils\"\n\nclass MailProbe\n  def self.run\n    ActionMailer::Base.delivery_method = :file\n    FileUtils.rm_rf(\"tmp/merged\")\n    FileUtils.rm_rf(\"tmp/mails\")\n    NoteMailer.with(via: \"api\").note.deliver_now\n    NoteMailer.with(via: \"event\").note.deliver_now\n    NoteMailer.with(loud: true).note.deliver_now\n    puts \"merged #{File.exist?(\"tmp/merged/a@example.com\")} #{File.exist?(\"tmp/mails/a@example.com\")}\"\n    FileUtils.rm_rf(\"tmp/merged\")\n    NoteMailer.with(loud: false).note.deliver_now\n    NoteMailer.with(via: \"api\").skipped.deliver_now\n    puts \"quiet #{File.exist?(\"tmp/merged/a@example.com\")} #{ActionMailer::Base.perform_deliveries}\"\n  end\nend\n",
        )
}

pub const DELIVERY_CLASS_LINES: [&str; 4] =
    ["api a@example.com Hi api api true from@example.com", "event a@example.com event x", "merged true false", "quiet false false"];
