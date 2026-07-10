use std::ops::ControlFlow;
use std::sync::atomic::{AtomicU64, Ordering};
use chumsky::span::Spanned;
use crate::expr::Expr;

pub mod span;
pub mod literal;
pub mod intrinsic;
pub mod op;
pub mod expr;
pub mod keyword;
pub mod statement;
pub mod pattern;

#[derive(Debug, Copy, Clone, Hash, Eq, PartialEq)]
pub struct NodeId(u64);

impl NodeId {
	pub fn new() -> Self {
		static COUNT: AtomicU64 = AtomicU64::new(0);
		// fixme: overflow
		Self(COUNT.fetch_add(1, Ordering::Relaxed))
	}
}

#[derive(Copy, Clone, Debug)]
pub struct Node<T> {
	pub inner: T,
	pub span: span::Span,
	pub id: NodeId,
}

impl<T> Node<T> {
	pub fn from_spanned(spanned: Spanned<T, span::Span>) -> Self {
		Self {
			inner: spanned.inner,
			span: spanned.span,
			id: NodeId::new(),
		}
	}
}

pub fn recursive_on_expr<'src, 'node, F: FnMut(&'node Node<Expr<'src>>)>(expr: &'node Node<Expr<'src>>, mut f: F) {
	fn inner<'src, 'node, F: FnMut(&'node Node<Expr<'src>>)>(expr: &'node Node<Expr<'src>>, f: &mut F) {
		f(expr);

		match &expr.inner {
			Expr::BinOp { lhs, rhs, .. } => {
				inner(lhs, f);
				inner(rhs, f);
			}
			Expr::UnaryOp { atom, .. } => {
				inner(atom, f);
			}
			Expr::Binding { expr, .. } => {
				inner(expr, f);
			}
			Expr::Literal(literal::Literal { content: Spanned { inner: literal::LiteralContent::Aggregate(exprs), .. }, .. }) => {
				for expr in exprs {
					inner(expr, f);
				}
			}
			_ => {},
		}
	}

	inner(expr, &mut f)
}
