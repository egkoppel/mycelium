use chumsky::input::{MapExtra, SliceInput, StrInput};
use chumsky::prelude::*;
use ast::expr::Expr;
use ast::literal::{Literal, LiteralContent};
use ast::Node;
use ast::pattern::{Pattern, PatternPart};
use ast::span::Span;

pub fn pattern<'src, I>(type_mandatory: bool) -> impl Parser<'src, I, Pattern<'src>, extra::Err<Rich<'src, char, Span>>> + Clone
where I: SliceInput<'src, Span = Span, Token = char, Slice = &'src str> + StrInput<'src>,
{
	let pat = pattern_part(type_mandatory).spanned()
			.separated_by(just(',').padded())
			.allow_trailing()
			.collect::<Box<_>>()
			.delimited_by(just('[').padded(), just(']').padded())
			.map(|pat_part| (pat_part, true))
			.or(
				pattern_part(type_mandatory).spanned().map(|part| Box::from([part]))
						.map(|pat_part| (pat_part, false))
			);

	pat.map(|(parts, is_aggregate)| Pattern { parts, is_aggregate })
}

fn pattern_part<'src, I>(type_mandatory: bool) -> impl Parser<'src, I, PatternPart<'src>, extra::Err<Rich<'src, char, Span>>> + Clone
where I: SliceInput<'src, Span = Span, Token = char, Slice = &'src str> + StrInput<'src>,
{
	let ident = text::ident().spanned().map(Node::from_spanned).padded();
	let ty = just(':').padded().ignore_then(text::ident().spanned());
	let part = if type_mandatory {
		ident.then(ty.map(Some)).boxed()
	} else {
		ident.then(ty.or_not()).boxed()
	};

	part.map(|(ident, ty)| {
	     PatternPart(ident, ty)
     })
}

pub fn literal<'src, I, E>(expr_parser: E) -> impl Parser<'src, I, Literal<'src>, extra::Err<Rich<'src, char, Span>>> + Clone
where I: SliceInput<'src, Span = Span, Token = char, Slice = &'src str> + StrInput<'src>,
      E: Parser<'src, I, Node<Expr<'src>>, extra::Err<Rich<'src, char, Span>>> + Clone
{
	let base10_num = text::int(10)
			.then(just('.').ignore_then(text::int(10)).to_slice().or_not())
			.then(just('e').ignore_then(just('-').or_not().then(text::int(10)).to_slice()).or_not())
			.map_with(|((integer, decimal), exponent): ((&str, Option<&str>), Option<&str>), _extra: &mut MapExtra<_, _>| {
				let integer = integer.parse().unwrap();
				let decimal = decimal.map(|decimal| decimal.parse::<f64>().unwrap());
				let exponent = exponent.map(|exponent| exponent.parse::<i32>().unwrap());

				if decimal.is_none() && exponent.is_none() {
					LiteralContent::Int(integer)
				} else {
					let integer = integer as f64;
					/*
					FIXME: emit warning span on lossy conversion
					let span = extra.span();
					extra.emit(Rich::custom(span, "fooo"));*/
					let decimal = decimal.unwrap_or(0.0);
					let exponent = exponent.unwrap_or(0);
					LiteralContent::Float((integer + decimal) * 10f64.powi(exponent))
				}
			});

	let base16_num = text::int(16)
			.map(|s: &str| LiteralContent::Int(u128::from_str_radix(s, 16).unwrap()));

	let num = choice((
		just("0x").ignore_then(just('0').repeated()).ignore_then(base16_num),
		just('0').repeated().ignore_then(base10_num),
	)).labelled("number");

	let aggregate = expr_parser
			.padded()
			.separated_by(just(',').padded())
			.collect::<Box<_>>()
			.delimited_by(just('['), just(']'))
			.map(|lit| LiteralContent::Aggregate(lit));

	let literal = choice((
		num,
		text::keyword("nullptr").to(LiteralContent::Nullptr),
		text::keyword("true").to(LiteralContent::Bool(true)),
		text::keyword("false").to(LiteralContent::Bool(false)),
		aggregate,
	)).spanned();

	literal.then(just('\'').ignore_then(text::ident()).spanned().or_not())
			.map(|(lit, suffix)| {
				Literal {
					content: lit,
					suffix,
				}
			})
			.labelled("literal")
}
