use crate::expr::Expr;
use crate::Node;
use crate::span::Spanned;

#[derive(Debug, Clone)]
pub enum LiteralContent<'src> {
    Bool(bool),
	Nullptr,
	Int(u128),
	Float(f64),
	Str(&'src str),
	Aggregate(Box<[Node<Expr<'src>>]>),
}

#[derive(Debug, Clone)]
pub struct Literal<'src> {
	pub content: Spanned<LiteralContent<'src>>,
	pub suffix: Option<Spanned<&'src str>>,
}
