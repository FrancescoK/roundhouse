//! A plain class's own macro the expansion folds at build time, where Ruby's answer turns on state the run shares:
//! a collection two names hold, a fold's write to a captured local, a write on the singleton class, a cached
//! attribute a replayed change makes another, a module's `included` hook. Each either expands to Ruby's answer, run
//! on CRuby, or is reported where it is called.

#[path = "support/emit_and_run.rs"]
#[allow(dead_code)]
mod emit_and_run;

const SCHEMA: &str = "ActiveRecord::Schema[8.1].define(version: 1) do\n  create_table \"widgets\", force: :cascade do |t|\n    t.string \"name\"\n  end\nend\n";

fn app(macro_body: &str, prelude: &str) -> emit_and_run::Overlay {
    let gadget = format!("{prelude}class Sprocket\n  def self.build\n{macro_body}\n  end\n\n  build\nend\n");
    emit_and_run::empty_app()
        .write("db/schema.rb", SCHEMA)
        .write("app/models/application_record.rb", "class ApplicationRecord < ActiveRecord::Base\n  primary_abstract_class\nend\n")
        .write("config/routes.rb", "Rails.application.routes.draw do\nend\n")
        .write("lib/sprocket.rb", &gadget)
}

fn assert_refused(macro_body: &str, prelude: &str, why: &str) {
    let errors = app(macro_body, prelude).check_errors();
    assert!(errors.iter().any(|e| e.contains("`build` defines methods this call does not expand") && e.contains(why)), "{errors:#?}");
}

fn assert_runs(macro_body: &str, prelude: &str, probe: &str, expected: &str) {
    let errors = app(macro_body, prelude).check_errors();
    assert!(!errors.iter().any(|e| e.contains("`build`")), "{errors:#?}");
    app(macro_body, prelude).run_ruby(&format!("got = ({probe})\nraise got.inspect unless got == {expected}\nputs \"PASS\"\n")).assert_passes();
}

#[test]
fn a_change_to_an_array_another_local_holds_is_refused() {
    assert_refused("    a = []\n    b = a\n    a << :x\n    define_method(:value) { b }", "", "changes an Array another name holds");
}

#[test]
fn a_change_to_a_hash_an_each_element_shares_is_refused() {
    assert_refused(
        "    rows = [{ \"name\" => 1 }]\n    rows.each { |row| row.symbolize_keys! }\n    define_method(:value) { rows }",
        "",
        "changes a Hash another name holds",
    );
}

#[test]
fn a_repeated_key_keeps_its_last_value() {
    assert_runs(
        "    row = { \"name\" => 1, name: 2 }\n    row.symbolize_keys!\n    define_method(:value) { row[:name] }\n    define_method(:names) { row.keys }",
        "",
        "[Sprocket.new.value, Sprocket.new.names]",
        "[2, [:name]]",
    );
}

#[test]
fn a_deep_symbolize_rewrites_nested_hashes() {
    assert_runs(
        "    row = { \"nested\" => { \"name\" => 1 }, \"list\" => [{ \"id\" => 2 }] }\n    row.deep_symbolize_keys!\n    define_method(:value) { row }",
        "",
        "Sprocket.new.value",
        "{ nested: { name: 1 }, list: [{ id: 2 }] }",
    );
}

#[test]
fn an_inject_writing_a_captured_local_is_refused() {
    assert_refused(
        "    names = []\n    ignored = [1].inject([]) { |acc, x| names << :a; acc }\n    define_method(:value) { names }",
        "",
        "changes a local it captures",
    );
}

#[test]
fn a_cached_attribute_a_replayed_push_changes_is_not_folded() {
    assert_refused(
        "    self.items = []\n    self.items.push(:y)\n    if self.items.empty?\n      define_method(:empty_case) { 1 }\n    else\n      define_method(:full_case) { 2 }\n    end",
        "class Sprocket\n  class << self\n    attr_accessor :items\n  end\nend\n\n",
        "a condition depends on a value known only when it runs",
    );
}

#[test]
fn a_singleton_method_of_the_metaclass_is_refused() {
    assert_refused(
        "    singleton_class.instance_eval do\n      define_singleton_method(:extra) { 1 }\n    end",
        "",
        "the singleton class's own singleton",
    );
}

#[test]
fn a_state_write_on_the_metaclass_is_refused() {
    assert_refused(
        "    singleton_class.instance_eval do\n      @tag = :meta\n      define_method(:value) { 1 }\n    end",
        "",
        "writes state on the singleton class",
    );
}

#[test]
fn an_included_hook_leaves_a_class_method_unknown() {
    let prelude = "module Hooky\n  def self.included(base)\n    base.define_singleton_method(:existing) { 1 }\n  end\nend\n\n";
    let body = "    if singleton_methods.include?(:existing)\n      define_method(:seen) { 1 }\n    else\n      define_method(:unseen) { 2 }\n    end";
    let errors = app(body, &format!("{prelude}class Sprocket\n  include Hooky\nend\n\n")).check_errors();
    assert!(errors.iter().any(|e| e.contains("`build` defines methods this call does not expand")), "{errors:#?}");
}

#[test]
fn an_included_hook_that_only_extends_adds_that_module_s_methods() {
    let prelude = "module Hooky\n  def self.included(base)\n    base.extend(Methods)\n  end\n\n  module Methods\n    def existing\n      1\n    end\n  end\nend\n\n";
    let body = "    if singleton_methods.include?(:existing)\n      define_method(:seen) { 1 }\n    else\n      define_method(:unseen) { 2 }\n    end";
    assert_runs(body, &format!("{prelude}class Sprocket\n  include Hooky\nend\n\n"), "[Sprocket.new.respond_to?(:seen), Sprocket.new.respond_to?(:unseen)]", "[true, false]");
}
