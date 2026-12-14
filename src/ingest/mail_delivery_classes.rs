//! Mail's own delivery API, as a mailer's code reaches it through the mail
//! it built (forem's `Deliverable` concern):
//!
//! ```ruby
//! message.delivery_method(DeliveryMethods::CustomerIo, options)
//! ```
//!
//! makes the mail deliver through `DeliveryMethods::CustomerIo.new(options).deliver!(mail)`.
//! The class arrives as a value (forem picks one of two in a local), which
//! the runtime cannot hold typed, so the call names it instead
//! (`__delivery_class(klass.name, options)`), and each root mailer gets a
//! `__deliver_through(name, settings, mail)` that constructs the app's
//! class of that name: every app class with a one-argument `deliver!`,
//! which is what Mail calls on a delivery method.
//!
//! A built-in method by its Symbol (`delivery_method(:smtp, settings)`)
//! is the runtime's `Message#delivery_method` as written.

use crate::app::App;
use crate::dialect::MethodReceiver;
use crate::expr::{Expr, ExprNode, Literal};
use crate::ident::Symbol;
use crate::span::Span;

/// The app's delivery classes: a class (not a module) with an instance
/// `deliver!` of one required parameter.
fn delivery_classes(app: &App) -> Vec<String> {
    let mut out: Vec<String> = app
        .library_classes
        .iter()
        .filter(|lc| !lc.is_module && !lc.is_file_constants())
        .filter(|lc| {
            lc.methods.iter().any(|m| {
                m.receiver == MethodReceiver::Instance
                    && m.name.as_str() == "deliver!"
                    && m.params.len() == 1
                    && m.params[0].default.is_none()
                    && !m.params[0].keyword
                    && !m.params[0].rest
            })
        })
        .map(|lc| lc.name.0.as_str().to_string())
        .collect();
    out.sort();
    out.dedup();
    out
}

/// `recv.delivery_method(klass, options)` with a first argument that is no Symbol: Mail's choice of a delivery class.
fn chooses_class(e: &Expr) -> bool {
    let ExprNode::Send { recv: Some(_), method, args, block: None, .. } = &*e.node else { return false };
    method.as_str() == "delivery_method"
        && (1..=2).contains(&args.len())
        && !matches!(&*args[0].node, ExprNode::Lit { value: Literal::Sym { .. } | Literal::Nil })
}

fn walk_mut(e: &mut Expr, f: &mut dyn FnMut(&mut Expr)) {
    f(e);
    e.node.for_each_child_mut(&mut |c| walk_mut(c, f));
}

fn walk(e: &Expr, f: &mut dyn FnMut(&Expr)) {
    f(e);
    e.node.for_each_child(&mut |c| walk(c, f));
}

/// Each call that chooses a class, by span.
fn choosing_calls(app: &App) -> Vec<Span> {
    let mut out = Vec::new();
    for lc in &app.library_classes {
        for m in &lc.methods {
            walk(&m.body, &mut |e| {
                if chooses_class(e) {
                    out.push(e.span);
                }
            });
        }
    }
    out
}

pub(crate) fn expand(app: &mut App) {
    if choosing_calls(app).is_empty() {
        return;
    }
    for lc in app.library_classes.iter_mut() {
        for m in lc.methods.iter_mut() {
            walk_mut(&mut m.body, &mut |e| {
                if !chooses_class(e) {
                    return;
                }
                let ExprNode::Send { method, args, .. } = &mut *e.node else { return };
                *method = Symbol::from("__delivery_class");
                let klass = args[0].clone();
                let span = klass.span;
                args[0] = Expr::new(
                    span,
                    ExprNode::Send { recv: Some(klass), method: Symbol::from("name"), args: vec![], block: None, parenthesized: false },
                );
                if args.len() == 1 {
                    args.push(Expr::new(span, ExprNode::Lit { value: Literal::Nil }));
                }
            });
        }
    }
    let classes = delivery_classes(app);
    let mailers = crate::lower::mailer_class_side::mailer_names(app);
    let mut arms = String::new();
    for name in &classes {
        arms.push_str(&format!("    when {name:?}\n      ::{name}.new(settings).deliver!(mail)\n"));
    }
    let body = if arms.is_empty() {
        "    raise ArgumentError, \"no delivery method #{name}\"\n".to_string()
    } else {
        format!("    case name\n{arms}    else\n      raise ArgumentError, \"no delivery method #{{name}}\"\n    end\n    nil\n")
    };
    let text = format!("class Generated\n  def __deliver_through(name, settings, mail)\n{body}  end\nend\n");
    let Ok(generated) =
        super::prism::scope(|| super::library_class::ingest_library_classes(text.as_bytes(), "<mail_delivery_classes>")).0
    else {
        return;
    };
    let Some(method) = generated.into_iter().flat_map(|c| c.methods).next() else { return };
    for lc in app.library_classes.iter_mut() {
        // A root mailer: its parent is no app or gem mailer (`Devise::Mailer`'s is its folded `parent_mailer`).
        let root = !lc.parent.as_ref().is_some_and(|p| mailers.contains(p.0.as_str().trim_start_matches("::")));
        if !root || !mailers.contains(lc.name.0.as_str()) {
            continue;
        }
        if lc.methods.iter().any(|m| m.receiver == MethodReceiver::Instance && m.name.as_str() == "__deliver_through") {
            continue;
        }
        let mut own = method.clone();
        own.enclosing_class = Some(lc.name.0.clone());
        lc.methods.push(own);
    }
}
