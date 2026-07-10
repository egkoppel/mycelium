use crate::{literal, op, pattern, Node};
use crate::span::Spanned;

#[derive(Debug, Clone)]
pub enum Expr<'src> {
	BinOp {
		op: Spanned<op::Binop>,
		lhs: Box<Node<Expr<'src>>>,
		rhs: Box<Node<Expr<'src>>>,
	},
	UnaryOp {
		op: Spanned<op::UnaryOp>,
		atom: Box<Node<Expr<'src>>>,
	},
	Literal(literal::Literal<'src>),
	Ident(&'src str),
	Binding {
		pattern: Spanned<pattern::Pattern<'src>>,
		expr: Box<Node<Expr<'src>>>,
	},
}
