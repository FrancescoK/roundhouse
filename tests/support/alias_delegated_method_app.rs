//! The app behind the alias-of-a-forwarder contract: `alias find_each each`
//! after `delegate :each, :size, to: :items` (active_hash's `Relation`).
//! Ruby's alias copies the forwarder `delegate` defined, so the alias
//! forwards too. Plain Ruby with ActiveSupport passes the probe. Shared by
//! the Ruby lane (emit_and_run) and the Spinel lane (spinel_toolchain).

use super::emit_and_run;

pub const SCRIPT: &str = r#"bag = Bag.new([1, 2, 3])
doubled = []
bag.find_each { |x| doubled << x * 2 }
got = [doubled, bag.count_all, bag.map { |x| x + 1 }]
raise got.inspect unless got == [[2, 4, 6], 3, [2, 3, 4]]
puts "probe passed"
"#;

pub fn app() -> emit_and_run::Overlay {
    emit_and_run::real_blog().write("app/models/bag.rb", r#"class Bag
  include Enumerable

  delegate :each, :size, to: :items

  alias find_each each
  alias count_all size

  attr_reader :items

  def initialize(items)
    @items = items
  end
end
"#)
}
