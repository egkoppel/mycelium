use chumsky::input::{SliceInput, StrInput};
use chumsky::prelude::*;
use ast::expr::Expr;
use ast::Node;
use ast::span::{Span, Spanned};
use ast::statement::Statement;

pub mod leaf;
pub mod expr;
pub mod statement;

pub fn block<'src, I>() -> impl Parser<'src, I, Vec<Node<Expr<'src>>>, extra::Err<Rich<'src, char, Span>>>
where I: SliceInput<'src, Span = Span, Token = char, Slice = &'src str> + StrInput<'src>,
{
	just('{').ignore_then(
		expr::expr().then_ignore(just(";")).padded().repeated().collect().padded()
	).then_ignore(just('}'))
}

pub fn file<'src, I>() -> impl Parser<'src, I, Vec<Node<Statement<'src>>>, extra::Err<Rich<'src, char, Span>>>
where I: SliceInput<'src, Span = Span, Token = char, Slice = &'src str> + StrInput<'src>,
{
	statement::statement().spanned().map(Node::from_spanned).padded().repeated().collect()
}
