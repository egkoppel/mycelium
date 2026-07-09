use std::collections::HashMap;
use std::ops::ControlFlow;
use std::sync::atomic::{AtomicU64, Ordering};
use ast::expr::Expr;
use ast::NodeId;
use ast::span::Span;

pub fn resolve<'src>(ast: &[ast::Node<Expr<'src>>]) -> (DefTable<'src>, Vec<Error>) {
	let mut table = DefTable::new();
	let mut errors = vec![];

	for expr in ast {
		ast::recursive_on_expr(expr, |expr| resolve_expr(expr, &mut table, &mut errors));
	}

	(table, errors)
}

fn resolve_expr<'src>(expr: &ast::Node<Expr<'src>>, table: &mut DefTable<'src>, errors: &mut Vec<Error>) -> ControlFlow<()> {
	match &expr.inner {
		Expr::Ident(ident) => {
			if let Some(&def_id) = table.defs.get(ident) {
				table.map.insert(expr.id, def_id);
			} else {
				errors.push(Error {
					span: expr.span,
				});
			}
			ControlFlow::Break(())
		},
		Expr::Binding { name, .. } => {
			if table.defs.contains_key(name.inner) {
				todo!()
			} else {
				let defid = DefId::new();
				table.defs.insert(name.inner, defid);
				table.map.insert(expr.id, defid);
				table.bindings.insert(defid, expr.id);
			}
			ControlFlow::Continue(())
		},
		_ => ControlFlow::Continue(()),
	}
}

#[derive(Debug)]
pub struct Error {
	pub span: Span,
}

#[derive(Debug)]
pub struct DefTable<'src> {
	defs: HashMap<&'src str, DefId>,
	map: HashMap<NodeId, DefId>,
	bindings: HashMap<DefId, NodeId>,
}

impl DefTable<'_> {
	fn new() -> Self {
		Self {
			defs: HashMap::new(),
			map: HashMap::new(),
			bindings: HashMap::new(),
		}
	}

	pub fn get_source_node(&self, node: NodeId) -> Option<NodeId> {
		let binding = self.map.get(&node)?;
		self.bindings.get(binding).map(|node| *node)
	}

	pub fn get_defid(&self, node: NodeId) -> Option<DefId> {
		self.map.get(&node).map(|defid| *defid)
	}
}

#[derive(Debug, Copy, Clone, Hash, Eq, PartialEq)]
pub struct DefId(u64);

impl DefId {
	pub fn new() -> Self {
		static COUNT: AtomicU64 = AtomicU64::new(0);
		// fixme: overflow
		Self(COUNT.fetch_add(1, Ordering::Relaxed))
	}
}
