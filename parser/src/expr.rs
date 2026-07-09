use chumsky::input::{SliceInput, StrInput};
use chumsky::pratt::{infix, left, none, prefix, right};
use chumsky::prelude::*;
use ast::expr::Expr;
use ast::op::{Binop, UnaryOp};
use ast::span::{Span, Spanned};
use ast::{Node, NodeId};
use crate::leaf;

pub fn binding<'src, I, E>(expr_parser: E) -> impl Parser<'src, I, Node<Expr<'src>>, extra::Err<Rich<'src, char, Span>>> + Clone
	where
			I: SliceInput<'src, Span = Span, Token = char, Slice = &'src str> + StrInput<'src>,
			E: Parser<'src, I, Node<Expr<'src>>, extra::Err<Rich<'src, char, Span>>> + Clone
{
	just("let").padded()
			.ignore_then(text::ident().spanned()) // ident
			.then(just(":").padded().ignore_then(text::ident().spanned()).or_not()) // ty
			.then(just("=").padded().ignore_then(expr_parser)) // initializer
			.map_with(|((ident, ty), initializer), extra| {
				Node {
					inner: Expr::Binding {
						name: ident,
						ty,
						expr: Box::new(initializer)
					},
					span: extra.span(),
					id: NodeId::new(),
				}
			})
}

pub fn expr<'src, I>() -> impl Parser<'src, I, Node<Expr<'src>>, extra::Err<Rich<'src, char, Span>>> + Clone
where I: SliceInput<'src, Span = Span, Token = char, Slice = &'src str> + StrInput<'src>,
{
	recursive(|expr| {
		let literal = leaf::literal()
				.map_with(|lit, extra| Node {
					inner: Expr::Literal(lit),
					span: extra.span(),
					id: NodeId::new(),
				})
				.padded();
		
		let ident = text::ident()
				.map_with(|ident, extra| Node {
					inner: Expr::Ident(ident),
					span: extra.span(),
					id: NodeId::new(),
				})
				.padded();

		let atom = literal
				.or(binding(expr.clone()))
				.or(ident)
				.or(expr.delimited_by(just('('), just(')')));

		let binop = |c, variant, associativity| {
			infix(
				associativity,
				just(c)
					.to(variant)
					.spanned()
					.padded(),
				|lhs: Node<_>, op: Spanned<_>, rhs: Node<_>, _| {
					let span = lhs.span.union(rhs.span.clone());

					Node {
						inner: Expr::BinOp {
							lhs: Box::new(lhs),
							rhs: Box::new(rhs),
							op,
						},
						span,
						id: NodeId::new(),
					}
				}
			)
		};

		let unop = |c, variant, associativity| {
			prefix(
				associativity,
				just(c)
						.to(variant)
						.spanned()
						.padded(),
				|op: Spanned<_>, atom: Node<_>, _| {
					let span = op.span.union(atom.span.clone());

					Node {
						inner: Expr::UnaryOp {
							atom: Box::new(atom),
							op,
						},
						span,
						id: NodeId::new(),
					}
				}
			)
		};

		atom.pratt((
			(binop("=", Binop::Assign, right(0)),
			binop("+=", Binop::AddAssign, right(0)),
			binop("-=", Binop::SubAssign, right(0)),
			binop("*=", Binop::MulAssign, right(0)),
			binop("/=", Binop::DivAssign, right(0)),
			binop("%=", Binop::RemAssign, right(0))),

			binop("==",  Binop::Eq,            none(10)),
			binop("!=",  Binop::Ne,            none(10)),

			binop("&&", Binop::And, left(20)),
			binop("||", Binop::And, left(21)),

			binop("<",   Binop::Less,          none(30)),
			binop("<=",  Binop::Le,            none(30)),
			binop(">",   Binop::Greater,       none(30)),
			binop(">=",  Binop::Ge,            none(30)),

			binop("<<",  Binop::LeftShift,     left(40)),
			binop(">>",  Binop::RightShift,    left(40)),

			binop("+",   Binop::Add,           left(50)),
			binop("-",   Binop::Sub,           left(50)),

			binop("*",   Binop::Mul,           left(60)),
			binop("/",   Binop::Div,           left(60)),
			binop("%",   Binop::Rem,           left(60)),

			unop("!",    UnaryOp::Not,         70),
			unop("-",    UnaryOp::Neg,         70),
			unop("*",    UnaryOp::Deref,       70),
			unop("&",    UnaryOp::Ref,         70),
			unop("&mut", UnaryOp::RefMut,      70),
			unop("@",    UnaryOp::Addr,        70),
			unop("@mut", UnaryOp::AddrMut,     70),

			binop(".",   Binop::MemberAccess,  left(80)),
			binop("~",   Binop::PointerOffset, left(80)),
		))
	})
}
