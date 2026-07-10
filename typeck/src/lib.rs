use std::collections::HashMap;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use ast::expr::Expr;
use ast::literal::{Literal, LiteralContent};
use ast::{Node, NodeId};
use ast::op::{Binop, UnaryOp};
use ast::pattern::Pattern;
use ast::span::{Span, Spanned};
use ast::statement::Statement;
use resolve::DefTable;

pub fn typeck(ast: &[ast::Node<Statement>], defs: &DefTable) -> (TypeTable, Vec<Error>) {
	let mut table = TypeTable::new();
	let mut errors = vec![];

	for statement in ast {
		match &statement.inner {
			Statement::FnDef { block, .. } => {
				for expr in &block.inner {
					infer_expr(expr, defs, &mut table, &mut errors);
				}
			}
		}
	}

	let finalized_types: HashMap<NodeId, Ty> = table.node_map
        .iter()
        .map(|(node_id, ty)| {
            let fully_solved = table.get(ty);
	        let defaulted = match fully_solved {
		        Ty::Int(IntTy::Var(_)) => Ty::Int(IntTy::I32),
		        Ty::Float(FloatTy::Var(_)) => Ty::Float(FloatTy::F64),
		        other => other.clone(),
	        };
            (*node_id, defaulted)
        })
        .collect();

	table.node_map = finalized_types;

	(table, errors)
}

pub fn infer_expr(expr: &ast::Node<Expr>, defs: &DefTable, table: &mut TypeTable, errors: &mut Vec<Error>) -> Ty {
	let ty = match &expr.inner {
		Expr::BinOp { op, lhs, rhs } => {
			let lhs_ty = infer_expr(&lhs, defs, table, errors);
			let rhs_ty = infer_expr(&rhs, defs, table, errors);

			match op.inner {
				Binop::Add | Binop::Sub | Binop::Mul | Binop::Div | Binop::Rem => {
					if let Err(error) = unify((&lhs_ty, lhs.span), (&rhs_ty, rhs.span), table) {
						errors.push(Error::new(error, expr.span));
					}

					lhs_ty
				},
				_ => todo!()
			}
		},
		Expr::UnaryOp { op, atom } => {
			let atom_ty = infer_expr(&atom, defs, table, errors);

			match op.inner {
				UnaryOp::Not => {
					if let Err(error) = unify((&atom_ty, atom.span), (&Ty::Bool, Span::dangling()), table) {
						errors.push(Error::new(error, expr.span));
					}

					Ty::Bool
				},
				UnaryOp::Neg => {
					atom_ty
				},
				_ => todo!()
			}
		}
		Expr::Literal(Literal { suffix: Some(suffix), .. }) => get_primitive_ty(suffix).unwrap(),
		Expr::Literal(Literal { content: Spanned { inner: LiteralContent::Bool(_), .. }, .. }) => Ty::Bool,
		Expr::Literal(Literal { content: Spanned { inner: LiteralContent::Int(_), .. }, .. }) => Ty::Int(IntTy::Var(TyId::new())),
		Expr::Literal(Literal { content: Spanned { inner: LiteralContent::Float(_), .. }, .. }) => Ty::Float(FloatTy::Var(TyId::new())),
		Expr::Literal(Literal { content: Spanned { inner: LiteralContent::Aggregate(parts), .. }, .. }) => {
			let tys = parts.iter().map(|part| infer_expr(part, defs, table, errors)).collect::<Box<_>>();
			Ty::Aggregate(tys)
		},
		Expr::Binding { pattern, expr: initializer_expr} => {
			let _ = infer_expr(initializer_expr, defs, table, errors);
			// don't unify the whole expression since `unify_pattern` will report more granular type errors

			let overall_pat_ty = unify_pattern(pattern, initializer_expr, table, errors);

			overall_pat_ty
		},
		Expr::Ident(ident) => {
			let source_node = defs.get_source_node(expr.id).unwrap_or_else(|| panic!("`{ident}` should be resolved by resolve"));
			let source_ty = table.node_map.get(&source_node).unwrap_or_else(|| panic!("resolve pointed to invalid {source_node:?} for `{ident}` at {:?}", expr.span));
			source_ty.clone()
		}
		e => todo!("{e:?}"),
	};

	let ty = table.get(&ty).clone();
	table.node_map.insert(expr.id, ty.clone());
	ty
}

fn unify(lhs: (&Ty, Span), rhs: (&Ty, Span), table: &mut TypeTable) -> Result<(), ErrorTy> {
	let lhs_ty = table.get(lhs.0);
	let rhs_ty = table.get(rhs.0);

	match (lhs_ty, rhs_ty) {
		(Ty::Bool, Ty::Bool) => Ok(()),
		(Ty::Int(ty1), Ty::Int(ty2)) if ty1 == ty2 => Ok(()),
		(Ty::Int(ty), Ty::Int(IntTy::Var(id))) | (Ty::Int(IntTy::Var(id)), Ty::Int(ty)) => {
			table.typevar_map.insert(*id, Ty::Int(*ty));
			Ok(())
		},
		(Ty::Var(ty1), Ty::Var(ty2)) if ty1 == ty2 => Ok(()),
		(Ty::Var(id), ty) | (ty, Ty::Var(id)) => {
			table.typevar_map.insert(*id, ty.clone());
			Ok(())
		}
		(ty1, ty2) => Err(ErrorTy::Mismatched {
			expected_ty: ty1.clone(),
			found_ty: ty2.clone(),
			expected_span: lhs.1,
			found_span: rhs.1,
		})
	}
}

fn unify_pattern(pattern: &Spanned<Pattern>, with: &Node<Expr>, table: &mut TypeTable, errors: &mut Vec<Error>) -> Ty {
	let mut parts = pattern.def_tys();

	let mut overall_ty = Ty::Unit;

	if let Some((part, part_ty)) = parts.next() {
		let part_ty = part_ty.map(|ty| get_primitive_ty(ty.inner).unwrap()).unwrap_or_else(|| Ty::Var(TyId::new()));
		table.node_map.insert(part.id, part_ty.clone());
		let with_ty = table.get_node_ty(with.id).unwrap().clone();
		if let Err(error) = unify((&part_ty, part.span), (&with_ty, with.span), table) {
			errors.push(Error::new(error, pattern.span));
		}
		overall_ty = part_ty;
	}

	if parts.next().is_some() { todo!("multiple bindings in pattern") }

	overall_ty
}

fn get_primitive_ty(ty: &str) -> Option<Ty> {
	Some(match ty {
		"u32" => Ty::Int(IntTy::U32),
		"u64" => Ty::Int(IntTy::U64),
		"i32" => Ty::Int(IntTy::I32),
		"i64" => Ty::Int(IntTy::I64),
		"f16" => Ty::Float(FloatTy::F16),
		"f32" => Ty::Float(FloatTy::F32),
		"f64" => Ty::Float(FloatTy::F64),
		"f128" => Ty::Float(FloatTy::F128),
		_ => return None,
	})
}

#[derive(Debug)]
pub struct TypeTable {
	node_map: HashMap<NodeId, Ty>,
	typevar_map: HashMap<TyId, Ty>,
}

impl TypeTable {
	fn new() -> Self {
		Self {
			node_map: HashMap::new(),
			typevar_map: HashMap::new(),
		}
	}

	fn get<'t>(&'t self, ty: &'t Ty) -> &'t Ty {
		match ty {
			Ty::Int(IntTy::Var(typevar)) |
			Ty::Float(FloatTy::Var(typevar)) |
			Ty::Var(typevar) => {
				if let Some(ty) = self.typevar_map.get(&typevar) {
					self.get(ty)
				} else {
					ty
				}
			}
			concrete => concrete,
		}
	}

	pub fn get_node_ty(&self, node: NodeId) -> Option<&Ty> {
		self.node_map.get(&node).map(|ty| self.get(ty))
	}
}

#[derive(Debug)]
pub struct Error {
	pub span: Span,
	pub ty: ErrorTy,
}

impl fmt::Display for ErrorTy {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			ErrorTy::Mismatched { expected_ty, found_ty , ..} => write!(f, "Found type {found_ty}, expected {expected_ty}"),
		}
	}
}

impl Error {
	pub fn new(error: ErrorTy, span: Span) -> Self {
		Self {
			span,
			ty: error,
		}
	}
}

#[derive(Clone, Debug)]
pub enum Ty {
	Int(IntTy),
	Float(FloatTy),
	Bool,
	Var(TyId),
	Unit,
	Bottom,
	Aggregate(Box<[Ty]>),
}

impl fmt::Display for Ty {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Unit => write!(f, "{{void}}"),
			Self::Bottom => write!(f, "{{never}}"),
			Self::Int(int) => write!(f, "{int}"),
			Self::Float(float) => write!(f, "{float}"),
			Self::Bool => write!(f, "bool"),
			Self::Aggregate(parts) => {
				write!(f, "[")?;
				for part in parts {
					write!(f, "{part}, ")?;
				}
				write!(f, "]")
			}
			Self::Var(num) => {
				if num.0 >= 26 { write!(f, "'{{{}}}", num.0) }
				else {
					let c = (('a' as u8) + num.0 as u8) as char;
					write!(f, "'{c}")
				}
			},
		}
	}
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum IntTy {
	U32,
	U64,
	I32,
	I64,
	Var(TyId),
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum FloatTy {
	F16,
	F32,
	F64,
	F128,
	Var(TyId),
}

impl fmt::Display for IntTy {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::U32 => write!(f, "u32"),
			Self::U64 => write!(f, "u64"),
			Self::I32 => write!(f, "i32"),
			Self::I64 => write!(f, "i64"),
			Self::Var(_) => write!(f, "{{integer}}"),
		}
	}
}

impl fmt::Display for FloatTy {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::F16 => write!(f, "f16"),
			Self::F32 => write!(f, "f32"),
			Self::F64 => write!(f, "f64"),
			Self::F128 => write!(f, "f128"),
			Self::Var(_) => write!(f, "{{float}}"),
		}
	}
}

#[derive(Debug)]
pub enum ErrorTy {
	Mismatched {
		expected_ty: Ty,
		found_ty: Ty,
		expected_span: Span,
		found_span: Span,
	},
}

#[derive(Debug, Copy, Clone, Hash, Eq, PartialEq)]
pub struct TyId(u64);

impl TyId {
	pub fn new() -> Self {
		static COUNT: AtomicU64 = AtomicU64::new(0);
		// fixme: overflow
		Self(COUNT.fetch_add(1, Ordering::Relaxed))
	}
}
