//! The app behind the class-variable-beside-class_attribute contract: a class
//! body that writes `@@instance_lock = Mutex.new` beside `extend` and a
//! `class_attribute` of names and literal options, and a `class << self`
//! loop defining methods over literal Symbols (active_hash's
//! `ActiveFile::Base`). None of them reads the class variable, so
//! the body's order is not needed. Plain Ruby with ActiveSupport passes the
//! probe. Shared by the Ruby lane (emit_and_run) and the Spinel lane
//! (spinel_toolchain).

use super::emit_and_run;

pub const SCRIPT: &str = r#"Locker.filename = "data.yml"
got = [Locker.guarded, Locker.filename, Locker.root_path, Locker.first_name, Locker.last_name]
raise got.inspect unless got == ["locker", "data.yml", nil, "first_name", "last_name"]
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

  class << self
    [:first_name, :last_name].each do |method|
      define_method(method) do
        method.to_s
      end
    end
  end

  def self.guarded
    @@instance_lock.synchronize { lock_name }
  end
end
"#)
}
