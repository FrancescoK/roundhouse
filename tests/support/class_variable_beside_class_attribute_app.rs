//! The app behind the class-variable-beside-class_attribute contract: a class
//! body that writes `@@instance_lock = Mutex.new` beside `extend` and a
//! `class_attribute` of names and literal options (active_hash's
//! `ActiveFile::Base`). Neither declaration reads the class variable, so
//! the body's order is not needed. Plain Ruby with ActiveSupport passes the
//! probe. Shared by the Ruby lane (emit_and_run) and the Spinel lane
//! (spinel_toolchain).

use super::emit_and_run;

pub const SCRIPT: &str = r#"Locker.filename = "data.yml"
got = [Locker.guarded, Locker.filename, Locker.root_path]
raise got.inspect unless got == ["locker", "data.yml", nil]
puts "probe passed"
"#;

pub fn app() -> emit_and_run::Overlay {
    emit_and_run::real_blog().write("app/models/locker.rb", r#"module Locking
  def lock_name
    "locker"
  end
end

class Locker
  extend Locking
  @@instance_lock = Mutex.new

  class_attribute :filename, :root_path, instance_reader: false, instance_writer: false

  def self.guarded
    @@instance_lock.synchronize { lock_name }
  end
end
"#)
}
