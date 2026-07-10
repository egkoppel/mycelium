use std::collections::HashMap;
use std::ops::ControlFlow;
use std::sync::atomic::{AtomicU64, Ordering};
use ast::expr::Expr;
use ast::NodeId;
use ast::span::Span;
use ast::statement::Statement;

pub fn resolve<'src>(ast: &[ast::Node<Statement<'src>>]) -> (DefTable<'src>, Vec<Error>) {
	let mut table = DefTable::new();
	let mut errors = vec![];

	for statement in ast {
		match &statement.inner {
			Statement::FnDef { ident, block, .. } => {
				let defid = DefId::new();
				table.ident_to_defid.insert(ident.inner, defid);
				table.bindings.insert(defid, statement.id);

				for expr in &block.inner {
					ast::recursive_on_expr(expr, |expr| resolve_expr(expr, &mut table, &mut errors));
				}
			}
		}
	}

	(table, errors)
}

fn resolve_expr<'src>(expr: &ast::Node<Expr<'src>>, table: &mut DefTable<'src>, errors: &mut Vec<Error>) -> ControlFlow<()> {
	match &expr.inner {
		Expr::Ident(ident) => {
			if let Some(&def_id) = table.ident_to_defid.get(ident) {
				table.ident_ref_map.insert(expr.id, def_id);
			} else {
				errors.push(Error {
					span: expr.span,
				});
			}
			ControlFlow::Break(())
		},
		Expr::Binding { pattern, .. } => {
			for (ident, _) in pattern.def_tys() {
				if table.ident_to_defid.contains_key(ident.inner) {
					todo!()
				} else {
					let defid = DefId::new();
					table.ident_to_defid.insert(ident.inner, defid);
					table.bindings.insert(defid, ident.id);
				}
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
	ident_to_defid: HashMap<&'src str, DefId>,
	ident_ref_map: HashMap<NodeId, DefId>,
	bindings: HashMap<DefId, NodeId>,
}

impl DefTable<'_> {
	fn new() -> Self {
		Self {
			ident_to_defid: HashMap::new(),
			ident_ref_map: HashMap::new(),
			bindings: HashMap::new(),
		}
	}

	pub fn get_source_node(&self, node: NodeId) -> Option<NodeId> {
		let binding = self.get_defid_for(node)?;
		self.bindings.get(&binding).map(|node| *node)
	}

	pub fn get_defid_for(&self, node: NodeId) -> Option<DefId> {
		self.ident_ref_map.get(&node).map(|defid| *defid)
	}

	pub fn get_defid_for_source(&self, node: NodeId) -> Option<DefId> {
		self.bindings.iter().find(|(def_id, node_id)| **node_id == node)
				.map(|(def_id, _)| *def_id)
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
