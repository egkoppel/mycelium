use chumsky::input::{SliceInput, StrInput};
use chumsky::prelude::*;
use ast::expr::Expr;
use ast::Node;
use ast::span::{Span, Spanned};

pub mod leaf;
pub mod expr;

pub fn block<'src, I>() -> impl Parser<'src, I, Vec<Node<Expr<'src>>>, extra::Err<Rich<'src, char, Span>>>
where I: SliceInput<'src, Span = Span, Token = char, Slice = &'src str> + StrInput<'src>,
{
	expr::expr().then_ignore(just(";")).padded().repeated().collect()
}
