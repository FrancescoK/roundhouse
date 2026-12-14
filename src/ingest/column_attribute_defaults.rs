//! `attribute :column, default: v` over one of the model's own table
//! columns (activerecord 8.1.4): the column keeps its type, reader and
//! storage, and a new record whose attributes do not name it starts at `v`
//! instead of the column default. A record read back keeps what the row
//! holds. A lambda's body runs with the class as `self` each time a record
//! is built, so `default: -> { defaults[:title] }` calls the class method.
//!
//! The declaration leaves the class body for `Model::attribute_defaults`,
//! which the constructor reads where it reads the column default
//! (`lower::model_to_library::schema`); left in the body, every reader of
//! `attribute` declarations would take it for a virtual attribute of its
//! own. What stays in the body is what stayed before: a declared type
//! other than the column's, a default this lowering does not read, an
//! enum column, a writer the model defines itself.

use crate::App;
use crate::dialect::ModelBodyItem;
use crate::expr::{Expr, ExprNode};
use crate::ident::Symbol;
use crate::lower::model_to_library::markers;

pub(super) fn apply(app: &mut App) {
    for model in &mut app.models {
        let Some(table) = app.schema.tables.get(&model.table.0) else { continue };
        let owner: Vec<Symbol> = model.name.0.as_str().split("::").map(Symbol::from).collect();
        let mut taken = Vec::new();
        for (i, item) in model.body.iter().enumerate() {
            let ModelBodyItem::Unknown { expr, .. } = item else { continue };
            let Some((name, default)) = column_default(expr, &model.body, table, &model.enums) else { continue };
            taken.push((i, name, as_class_body(default, &owner)));
        }
        for (i, _, _) in taken.iter().rev() {
            model.body.remove(*i);
        }
        model.attribute_defaults.extend(taken.into_iter().map(|(_, name, default)| (name, default)));
    }
}

/// The column an `attribute` call defaults, and its default, when the column keeps its own type.
pub(crate) fn column_default(
    expr: &Expr,
    body: &[ModelBodyItem],
    table: &crate::schema::Table,
    enums: &indexmap::IndexMap<Symbol, Vec<(String, crate::expr::Literal)>>,
) -> Option<(Symbol, Expr)> {
    let ExprNode::Send { recv: None, method, args, block: None, .. } = &*expr.node else { return None };
    if method.as_str() != "attribute" || markers::default_beside_source_writer(body, args) {
        return None;
    }
    let (name, ty, options) = match markers::attribute_api_decl(args) {
        Some(decl) => (decl.name.clone(), decl.ty.cloned(), decl.options?),
        // Not refused for a String default with no type, as a virtual attribute is: the column's type casts it.
        None => match args.as_slice() {
            [name, options] => match &*name.node {
                ExprNode::Lit { value: crate::expr::Literal::Sym { value } } => (value.clone(), None, options),
                _ => return None,
            },
            _ => return None,
        },
    };
    let column = table.columns.iter().find(|c| c.name == name)?;
    if enums.contains_key(&name) || ty.is_some_and(|ty| !markers::attribute_matches_column(ty.as_str(), column)) {
        return None;
    }
    let default = markers::attribute_api_default(options)??;
    Some((name, default))
}

/// The default read where a record is built: a receiverless call or `self` in the lambda is the declaring class's.
pub(crate) fn as_class_body(mut expr: Expr, owner: &[Symbol]) -> Expr {
    fn walk(e: &mut Expr, owner: &[Symbol]) {
        e.node.for_each_child_mut(&mut |c| walk(c, owner));
        let span = e.span;
        let class = || Expr::new(span, ExprNode::Const { path: owner.to_vec() });
        match &mut *e.node {
            ExprNode::SelfRef => *e = class(),
            ExprNode::Send { recv: recv @ None, .. } => *recv = Some(class()),
            _ => {}
        }
    }
    walk(&mut expr, owner);
    expr
}
