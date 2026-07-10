use crate::{expr, pattern, Node};
use crate::span::Spanned;

#[derive(Debug, Clone)]
pub enum Statement<'src> {
	FnDef {
		ident: Spanned<&'src str>,
		args: Box<[Spanned<pattern::Pattern<'src>>]>,
		ret: Option<Spanned<&'src str>>,
		block: Spanned<Vec<Node<expr::Expr<'src>>>>,
	},
}
