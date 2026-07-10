use chumsky::error::Rich;
use chumsky::{extra, Parser};
use chumsky::input::{SliceInput, StrInput};
use chumsky::prelude::*;
use chumsky::text::keyword;
use ast::expr::Expr;
use ast::Node;
use ast::span::Span;
use ast::statement::Statement;
use crate::{block, expr, leaf};

pub fn statement<'src, I>() -> impl Parser<'src, I, Statement<'src>, extra::Err<Rich<'src, char, Span>>>
where I: SliceInput<'src, Span = Span, Token = char, Slice = &'src str> + StrInput<'src>,
{
	let function = keyword("func").padded()
			.ignore_then(text::ident().spanned())
			.then(
				leaf::pattern_with_ty()
						.spanned()
						.padded()
						.separated_by(just(','))
						.allow_trailing()
						.collect::<Box<_>>()
						.delimited_by(just('('), just(')'))
						.padded()
			)
			.then(block().spanned());
	function.map(|((ident, pattern), block)| {
		Statement::FnDef {
			ident,
			args: pattern,
			ret: None,
			block,
		}
	})
}
