//! Executable subset of Pearlite. Only validated operations reach generated Rust.
use std::collections::BTreeMap;

use pearlite_syn::{Term, TermArm, TermMatch};
use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::{BinOp, Error, Lit, Member, Pat, Result, UnOp};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    I8,
    U8,
    WideOutput,
    U16,
    U32,
    I32,
    Flags,
    Status,
    Bytes,
    Output,
}

pub fn lower(t: &Term, env: &BTreeMap<String, Kind>, post: bool) -> Result<TokenStream> {
    Compiler { env, post }.predicate(t)
}

pub fn top_implication(t: &Term) -> Option<(&Term, &Term)> {
    match peel(t) {
        Term::Impl(i) => Some((&i.hyp, &i.cons)),
        _ => None,
    }
}

pub(super) fn peel(mut t: &Term) -> &Term {
    loop {
        t = match t {
            Term::Paren(p) => &p.expr,
            Term::Group(g) => &g.expr,
            _ => return t,
        };
    }
}

pub(super) fn name(t: &Term) -> Option<&Ident> {
    match peel(t) {
        Term::Path(p) if p.inner.qself.is_none() && p.inner.attrs.is_empty() => {
            p.inner.path.get_ident()
        }
        _ => None,
    }
}

/// Return the object in `object@.len()`. Never forward an arbitrary method call.
pub(super) fn length_of(t: &Term) -> Option<&Term> {
    let Term::MethodCall(m) = peel(t) else {
        return None;
    };
    if m.method != "len" || !m.args.is_empty() || m.turbofish.is_some() {
        return None;
    }
    let Term::View(v) = peel(&m.receiver) else {
        return None;
    };
    Some(peel(&v.term))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    // Inclusive range of all possible values, ignoring any requires clauses.
    // Replayed inputs must be safe to evaluate before they pass those clauses.
    Integer(i128, i128),
    Boolean,
}

// Prove each intermediate fits i128 when generating the Rust expression.
// Use both endpoint pairs for subtraction and all four corners for products.
// Restrict division to the domain where mathematical and Rust rounding agree.
fn arithmetic(op: &BinOp, lhs: Sort, rhs: Sort, divisor: &Term) -> Result<Sort> {
    let (Sort::Integer(a, b), Sort::Integer(c, d)) = (lhs, rhs) else {
        return Err(Error::new_spanned(op, "expected two integer operands"));
    };
    let overflow = || Error::new_spanned(op, "arithmetic may exceed the i128 runtime range");
    let (lo, hi) = match op {
        BinOp::Add(_) => (
            a.checked_add(c).ok_or_else(overflow)?,
            b.checked_add(d).ok_or_else(overflow)?,
        ),
        BinOp::Sub(_) => (
            a.checked_sub(d).ok_or_else(overflow)?,
            b.checked_sub(c).ok_or_else(overflow)?,
        ),
        BinOp::Mul(_) => {
            let products = [
                a.checked_mul(c).ok_or_else(overflow)?,
                a.checked_mul(d).ok_or_else(overflow)?,
                b.checked_mul(c).ok_or_else(overflow)?,
                b.checked_mul(d).ok_or_else(overflow)?,
            ];
            (
                *products.iter().min().unwrap(),
                *products.iter().max().unwrap(),
            )
        }
        BinOp::Div(_) | BinOp::Rem(_) => {
            let n = integer_literal(divisor)?;
            if a < 0 || n <= 0 {
                return Err(Error::new_spanned(
                    op,
                    "division and remainder require a nonnegative dividend and a positive literal divisor",
                ));
            }
            if matches!(op, BinOp::Div(_)) {
                (a / n, b / n)
            } else {
                (0, b.min(n - 1))
            }
        }
        _ => unreachable!("only arithmetic operators reach interval inference"),
    };
    Ok(Sort::Integer(lo, hi))
}

struct Compiler<'a> {
    env: &'a BTreeMap<String, Kind>,
    post: bool,
}

impl Compiler<'_> {
    fn variable<'t>(&self, t: &'t Term) -> Result<(&'t Ident, Kind)> {
        let id = name(t).ok_or_else(|| Error::new_spanned(t, "expected a parameter name"))?;
        if id == "result" {
            if !self.post {
                return Err(Error::new_spanned(id, "result is only in scope in ensures"));
            }
            return Ok((id, Kind::I32));
        }
        let kind = self
            .env
            .get(&id.to_string())
            .ok_or_else(|| Error::new_spanned(id, format!("unknown contract parameter `{id}`")))?;
        Ok((id, *kind))
    }

    fn predicate(&self, t: &Term) -> Result<TokenStream> {
        let (sort, code) = self.expression(t)?;
        if sort != Sort::Boolean {
            return Err(Error::new_spanned(t, "expected a boolean predicate"));
        }
        Ok(code)
    }

    // These are the only callable text relations. Lower whole typed applications
    // to independent standard-library observations, never arbitrary Rust paths.
    fn text_model(&self, call: &pearlite_syn::TermCall) -> Result<TokenStream> {
        let unsupported = || Error::new_spanned(call, "unsupported text model or argument shape");
        let Term::Path(func) = peel(&call.func) else {
            return Err(unsupported());
        };
        if !self.post
            || func.inner.qself.is_some()
            || !func.inner.attrs.is_empty()
            || call.args.iter().any(|arg| !arg.trigger.is_empty())
        {
            return Err(unsupported());
        }
        let path = &func.inner.path;
        let mut args = call.args.iter().map(|arg| &*arg.term);
        let Some(Term::View(ret)) = args.next_back().map(peel) else {
            return Err(unsupported());
        };
        if !name(&ret.term).is_some_and(|id| id == "result") {
            return Err(unsupported());
        }
        let (dst, kind) = self.variable(args.next_back().ok_or_else(unsupported)?)?;
        let capacity = match kind {
            Kind::Output => quote!(#dst.unwrap_or(0)),
            Kind::WideOutput => quote!(#dst),
            _ => return Err(unsupported()),
        };
        let temp_path = *path == syn::parse_quote!(crate::models::wide::temp_path_written);
        if kind == Kind::Output
            && (temp_path || *path == syn::parse_quote!(crate::models::wide::path_written))
            && args.len() == 0
        {
            return Ok(quote!({
                #capacity == __wc_units.len()
                    && usize::try_from(result).is_ok_and(|n| n > 0
                        && __wc_units.iter().position(|u| *u == 0) == Some(n)
                        && (!#temp_path || __wc_units[n - 1] == u16::from(b'\\')))
            }));
        }
        if (kind == Kind::Output
            && *path == syn::parse_quote!(crate::models::wide::terminated_output)
            || kind == Kind::WideOutput
                && *path == syn::parse_quote!(crate::models::wide::terminated))
            && args.next().is_none()
        {
            return Ok(quote!({
                #capacity == __wc_units.len()
                    && usize::try_from(result).is_ok_and(|n| n > 0
                        && __wc_units.iter().position(|u| *u == 0) == Some(n - 1))
            }));
        }
        let (src, input) = self.variable(args.next().ok_or_else(unsupported)?)?;
        if args.next().is_some() || input != Kind::Bytes || kind != Kind::Output {
            return Err(unsupported());
        }
        if *path == syn::parse_quote!(crate::models::utf8::strict_count) {
            return Ok(quote!({
                let size = std::str::from_utf8(#src).ok()
                    .map(|s| s.encode_utf16().count())
                    .filter(|&n| #capacity == 0 || n <= #capacity)
                    .unwrap_or(0);
                usize::try_from(result) == Ok(size) || (#dst == Some(0) && result == 0)
            }));
        }
        if *path == syn::parse_quote!(crate::models::utf8::strict_write) {
            return Ok(quote!({
                #capacity == __wc_units.len() && result > 0
                    && usize::try_from(result).ok()
                        .and_then(|n| __wc_units.get(..n))
                        .is_some_and(|prefix| std::str::from_utf8(#src)
                            .is_ok_and(|s| s.encode_utf16().eq(prefix.iter().copied())))
            }));
        }
        Err(unsupported())
    }

    fn expression(&self, t: &Term) -> Result<(Sort, TokenStream)> {
        use Sort::{Boolean, Integer};
        let t = peel(t);
        match t {
            Term::Call(call) => Ok((Boolean, self.text_model(call)?)),
            Term::Impl(i) => {
                let hyp = self.predicate(&i.hyp)?;
                let cons = self.predicate(&i.cons)?;
                Ok((Boolean, quote!(!(#hyp) || (#cons))))
            }
            Term::Binary(b) => {
                let op = &b.op;
                let (l, left) = self.expression(&b.left)?;
                let (r, right) = self.expression(&b.right)?;
                let code = quote!((#left) #op (#right));
                match op {
                    BinOp::Add(_)
                    | BinOp::Sub(_)
                    | BinOp::Mul(_)
                    | BinOp::Div(_)
                    | BinOp::Rem(_) => {
                        return Ok((arithmetic(op, l, r, &b.right)?, code));
                    }
                    BinOp::Eq(_) | BinOp::Ne(_) if (l == Boolean) != (r == Boolean) => {
                        return Err(Error::new_spanned(t, "equality requires like types"));
                    }
                    BinOp::Eq(_) | BinOp::Ne(_) => {}
                    BinOp::And(_) | BinOp::Or(_) => {
                        if l != Boolean || r != Boolean {
                            return Err(Error::new_spanned(t, "expected two boolean operands"));
                        }
                    }
                    BinOp::Lt(_) | BinOp::Le(_) | BinOp::Gt(_) | BinOp::Ge(_) => {
                        if l == Boolean || r == Boolean {
                            return Err(Error::new_spanned(t, "expected two integer operands"));
                        }
                    }
                    _ => {
                        return Err(Error::new_spanned(
                            op,
                            "unsupported Pearlite binary operator",
                        ));
                    }
                }
                Ok((Boolean, code))
            }
            Term::Unary(u) if matches!(u.op, UnOp::Not(_)) => {
                let inner = self.predicate(&u.expr)?;
                Ok((Boolean, quote!(!(#inner))))
            }
            Term::Lit(l) if matches!(l.lit, Lit::Bool(_)) => {
                let value = &l.lit;
                Ok((Boolean, quote!(#value)))
            }
            Term::Lit(_) | Term::Unary(_) => {
                let value = integer_literal(t)?;
                Ok((Integer(value, value), quote!(#value)))
            }
            Term::View(v) => {
                if let Some(value) = projected_integer(t) {
                    return Ok((Integer(value, value), quote!(#value)));
                }
                let (id, range) = match peel(&v.term) {
                    Term::Field(f) => {
                        let (id, kind) = self.variable(&f.base)?;
                        if !matches!(kind, Kind::Flags | Kind::Status)
                            || !matches!(&f.member, Member::Unnamed(n) if n.index == 0)
                        {
                            return Err(Error::new_spanned(
                                f,
                                "only the .0 field of flags or status is supported",
                            ));
                        }
                        if kind == Kind::Status {
                            (id, Integer(i128::from(i32::MIN), i128::from(i32::MAX)))
                        } else {
                            (id, Integer(0, i128::from(u32::MAX)))
                        }
                    }
                    base => {
                        let (id, kind) = self.variable(base)?;
                        let range = match kind {
                            Kind::U16 => Integer(0, i128::from(u16::MAX)),
                            Kind::I8 => Integer(i128::from(i8::MIN), i128::from(i8::MAX)),
                            Kind::U8 => Integer(0, i128::from(u8::MAX)),
                            Kind::U32 => Integer(0, i128::from(u32::MAX)),
                            // The shared monitor widens signed and unsigned return values.
                            Kind::I32 if id == "result" => {
                                Integer(i128::from(i64::MIN), i128::from(i64::MAX))
                            }
                            Kind::I32 => Integer(i128::from(i32::MIN), i128::from(i32::MAX)),
                            _ => {
                                return Err(Error::new_spanned(
                                    base,
                                    "expected a scalar view, flags.0@ or a slice length",
                                ));
                            }
                        };
                        (id, range)
                    }
                };
                Ok((range, quote!(i128::from(#id))))
            }
            Term::MethodCall(_) => {
                let base =
                    length_of(t).ok_or_else(|| Error::new_spanned(t, "expected slice@.len()"))?;
                let (id, kind) = self.variable(base)?;
                if kind == Kind::WideOutput {
                    return Ok((Integer(0, i128::from(u64::MAX)), quote!(#id as i128)));
                }
                if kind != Kind::Bytes {
                    return Err(Error::new_spanned(t, "expected a byte slice for .len()"));
                }
                Ok((Integer(0, i128::from(u64::MAX)), quote!(#id.len() as i128)))
            }
            Term::Match(m) => {
                let (id, kind) = self.variable(&m.expr)?;
                if kind != Kind::Output || !is_capacity(m) {
                    return Err(Error::new_spanned(
                        m,
                        "expected match output { None => 0, Some(b) => (*b)@.len() }",
                    ));
                }
                Ok((
                    Integer(0, i128::from(u64::MAX)),
                    quote!(#id.unwrap_or(0) as i128),
                ))
            }
            _ => Err(Error::new_spanned(
                t,
                "unsupported Pearlite term in a runtime predicate",
            )),
        }
    }
}

// Only fixed-width primitive limits with an explicit Pearlite view are
// portable across the build host and Windows target. Never resolve a path
// by suffix, or forward arbitrary contract expressions into generated Rust.
fn primitive_limit(t: &Term) -> Option<i128> {
    let Term::Path(p) = peel(t) else {
        return None;
    };
    let path = &p.inner.path;
    if !p.inner.attrs.is_empty()
        || p.inner.qself.is_some()
        || path.leading_colon.is_some()
        || path.segments.len() != 2
        || path.segments.iter().any(|s| !s.arguments.is_none())
    {
        return None;
    }
    let ty = &path.segments[0].ident;
    let limit = &path.segments[1].ident;
    let maximum = limit == "MAX";
    if !maximum && limit != "MIN" {
        return None;
    }
    macro_rules! limits {
        ($($primitive:ident),+) => {
            $(
                if ty == stringify!($primitive) {
                    return Some(i128::from(if maximum { $primitive::MAX } else { $primitive::MIN }));
                }
            )+
        };
    }
    limits!(i8, i16, i32, i64, i128, u8, u16, u32, u64);
    None
}

pub(super) fn projected_integer(t: &Term) -> Option<i128> {
    let t = peel(t);
    let Term::View(view) = t else {
        return None;
    };
    primitive_limit(&view.term).or_else(|| super::constants::sdk_integer(t))
}

// Strategy inference and monitors must resolve a constant to the same value.
// Restrict unary negation to a literal so it cannot overflow at runtime.
pub(super) fn integer_literal(t: &Term) -> Result<i128> {
    if let Some(value) = projected_integer(t) {
        return Ok(value);
    }
    let (negative, value) = match peel(t) {
        Term::Unary(u) if matches!(u.op, UnOp::Neg(_)) => (true, peel(&u.expr)),
        other => (false, other),
    };
    if let Term::Lit(l) = value
        && let Lit::Int(n) = &l.lit
        && n.suffix().is_empty()
    {
        let overflow = || Error::new_spanned(t, "integer literal exceeds the i128 runtime range");
        let n = n.base10_parse::<u128>().map_err(|_| overflow())?;
        if negative && n == i128::MIN.unsigned_abs() {
            return Ok(i128::MIN);
        }
        let n = i128::try_from(n).map_err(|_| overflow())?;
        return Ok(if negative { -n } else { n });
    }
    Err(Error::new_spanned(
        t,
        "expected an unsuffixed integer literal",
    ))
}

fn binding(pat: &Pat) -> Option<&Ident> {
    match pat {
        Pat::Ident(p)
            if p.attrs.is_empty()
                && p.by_ref.is_none()
                && p.mutability.is_none()
                && p.subpat.is_none() =>
        {
            Some(&p.ident)
        }
        _ => None,
    }
}

// Validate the complete idiom, including the binding in the Some arm.
// Merely spotting a match on the output could silently change the contract.
pub(super) fn is_capacity(m: &TermMatch) -> bool {
    let [a, b] = m.arms.as_slice() else {
        return false;
    };
    let none = |arm: &TermArm| {
        binding(&arm.pat).is_some_and(|id| id == "None")
            && integer_literal(&arm.body).ok() == Some(0)
    };
    let some = |arm: &TermArm| {
        let Pat::TupleStruct(p) = &arm.pat else {
            return false;
        };
        if !p.attrs.is_empty()
            || p.qself.is_some()
            || !p.path.is_ident("Some")
            || p.elems.len() != 1
        {
            return false;
        }
        let Some(id) = binding(&p.elems[0]) else {
            return false;
        };
        let Some(Term::Unary(u)) = length_of(&arm.body) else {
            return false;
        };
        id != "None" && id != "Some" && matches!(u.op, UnOp::Deref(_)) && name(&u.expr) == Some(id)
    };
    a.guard.is_none() && b.guard.is_none() && ((none(a) && some(b)) || (some(a) && none(b)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::{Expr, parse_quote};

    fn compile(input: TokenStream, post: bool) -> Result<Expr> {
        let env = BTreeMap::from([
            ("page".into(), Kind::U32),
            ("port".into(), Kind::U16),
            ("signed".into(), Kind::I32),
            ("flags".into(), Kind::Flags),
            ("src".into(), Kind::Bytes),
            ("dst".into(), Kind::Output),
        ]);
        let term = syn::parse2(input).expect("invalid Pearlite fixture");
        syn::parse2(lower(&term, &env, post)?)
    }

    #[test]
    fn model_lowering_requires_a_reviewed_path_and_typed_arguments() {
        for term in [
            quote!(crate::models::utf8::strict_write(src, dst, result@)),
            quote!(crate::models::utf8::strict_count(src, dst, result@)),
            quote!(crate::models::wide::terminated_output(dst, result@)),
            quote!(crate::models::wide::path_written(dst, result@)),
        ] {
            compile(term.clone(), true).unwrap();
            assert!(compile(term, false).is_err());
        }
        for term in [
            quote!(other::models::utf8::strict_write(src, dst, result@)),
            quote!(crate::models::utf8::strict_write(dst, src, result@)),
            quote!(crate::models::utf8::strict_write(src, dst, page@)),
            quote!(crate::models::utf8::strict_count(src, dst, result@ + 1)),
            quote!(crate::models::utf8::strict_count(src, dst, result)),
            quote!(crate::models::wide::terminated(dst, result@)),
            quote!(crate::models::wide::terminated_output(src, result@)),
        ] {
            assert!(compile(term.clone(), true).is_err(), "accepted {term}");
        }
    }

    #[test]
    fn implication_keeps_guard_and_consequent_grouped() {
        let clause = quote!(((result@ > 0 ==> result@ <= src@.len())));
        let term = syn::parse2(clause.clone()).unwrap();
        let (hyp, cons) = top_implication(&term).unwrap();
        assert!(matches!(hyp, Term::Binary(_)));
        assert!(top_implication(cons).is_none());
        let expected: Expr = parse_quote!(
            !((i128::from(result)) > (0i128)) || ((i128::from(result)) <= (src.len() as i128))
        );
        assert_eq!(compile(clause, true).unwrap(), expected);
    }

    #[test]
    fn only_exact_capacity_matches_are_lowered() {
        for arms in [
            quote!(None => 0, Some(b) => (*b)@.len()),
            quote!(Some(buf) => (*buf)@.len(), None => 0),
        ] {
            let expr = compile(quote!((match dst { #arms }) > 0), false).unwrap();
            let expected: Expr = parse_quote!((dst.unwrap_or(0) as i128) > (0i128));
            assert_eq!(expr, expected);
        }
        for arms in [
            quote!(None => 1, Some(b) => (*b)@.len()),
            quote!(None => 0, Some(b) => (*src)@.len()),
            quote!(None => 0, Some(None) => (*None)@.len()),
            quote!(None => 0, Some(b) if true => (*b)@.len()),
            quote!(None => 0, Some(b) => b@.len()),
            quote!(None => 0, _ => 0),
            quote!(None => 0),
        ] {
            assert!(compile(quote!((match dst { #arms }) > 0), false).is_err());
        }
    }

    #[test]
    fn views_comparisons_and_booleans() {
        compile(quote!(page@ == 65001 && (flags.0@ == 8 || !true)), false).unwrap();
        compile(quote!((src@.len() != 0) == false), false).unwrap();
        compile(quote!(result@ >= -1 && result@ < 0xFF), true).unwrap();
    }

    #[test]
    fn exact_primitive_limits_lower_to_mathematical_integers() {
        for (view, value) in [
            (quote!(i8::MIN@), i128::from(i8::MIN)),
            (quote!(i16::MAX@), i128::from(i16::MAX)),
            (quote!(i32::MIN@), i128::from(i32::MIN)),
            (quote!(i64::MAX@), i128::from(i64::MAX)),
            (quote!(i128::MIN@), i128::MIN),
            (quote!(u8::MAX@), i128::from(u8::MAX)),
            (quote!(u16::MAX@), i128::from(u16::MAX)),
            (quote!((u32::MAX)@), i128::from(u32::MAX)),
            (quote!(u64::MAX@), i128::from(u64::MAX)),
        ] {
            let term: Term = syn::parse2(view.clone()).unwrap();
            assert_eq!(integer_literal(&term).unwrap(), value);
            let expected: Expr = parse_quote!((i128::from(page)) <= (#value));
            assert_eq!(compile(quote!(page@ <= #view), false).unwrap(), expected);
        }
        compile(quote!(result@ < (i32::MAX@ + 1)), true).unwrap();
        compile(quote!(result@ > (i32::MIN@ - 1)), true).unwrap();
    }

    #[test]
    fn named_limits_reject_unreviewed_paths_and_overflow() {
        for value in [
            quote!(u32::MAX),
            quote!(other::u32::MAX@),
            quote!(::u32::MAX@),
            quote!(u32::<u8>::MAX@),
            quote!(u32::BITS@),
            quote!(page::MAX@),
            quote!(usize::MAX@),
            quote!(isize::MIN@),
            quote!(u128::MAX@),
            quote!(i128::MIN@ - 1),
            quote!(i128::MAX@ + 1),
        ] {
            assert!(
                compile(quote!(page@ == #value), false).is_err(),
                "accepted {value}"
            );
        }
    }

    #[test]
    fn arithmetic_preserves_integer_views_and_grouping() {
        let clause = quote!(result@ == (port@ % 256) * 256 + port@ / 256);
        let expected: Expr = parse_quote!(
            (i128::from(result))
                == ((((i128::from(port)) % (256i128)) * (256i128))
                    + ((i128::from(port)) / (256i128)))
        );
        assert_eq!(compile(clause, true).unwrap(), expected);
        compile(quote!(page@ + 1 == 3), false).unwrap();
        compile(quote!((page@ * 10 + 3 - 1) / 10 == page@), false).unwrap();
        compile(quote!(signed@ * -2 <= 4294967296), false).unwrap();
        compile(quote!((port@ - 65536) * -1 > 0), false).unwrap();
    }

    #[test]
    fn arithmetic_rejects_runtime_overflow_and_ambiguous_rounding() {
        for bad in [
            quote!(port@ / 0 == 0),
            quote!(port@ % -2 > 0),
            quote!(port@ / (1 + 1) >= 0),
            quote!(page@ % port@ == 0),
            quote!(signed@ / 2 == 0),
            quote!(result@ % 2 == 1),
            quote!((page@ - 1) % 256 == 0),
            quote!(true + 1 == 2),
            quote!(page@ * page@ * page@ * page@ > 0),
            quote!(result@ * result@ * 2 > 0),
            quote!(170141183460469231731687303715884105727 + port@ >= 0),
            quote!(-170141183460469231731687303715884105728 - port@ <= 0),
            quote!((-170141183460469231731687303715884105728) * -1 > 0),
        ] {
            assert!(compile(bad.clone(), true).is_err(), "accepted {bad}");
        }
    }

    #[test]
    fn rejects_scope_type_and_unsupported_expression_errors() {
        for bad in [
            quote!(result@ == 0),
            quote!(unknown@ == 0),
            quote!(flags.1@ == 0),
            quote!(page.0@ == 0),
            quote!(flags@ == 0),
            quote!(dst@.len() == 0),
            quote!(src@.len(1) == 0),
            quote!(src@.is_empty()),
            quote!(page@ == true),
            quote!(false < true),
            quote!(page@ && true),
            quote!(false ==> 1),
            quote!(page@ & 1 == 1),
            quote!(forall<i: Int> i == i),
            quote!((^src)@.len() > 0),
            quote!(some::page@ == 0),
            quote!(page@),
            quote!(page@ == 1u32),
            quote!(page@ == 170141183460469231731687303715884105728),
        ] {
            assert!(compile(bad.clone(), false).is_err(), "accepted {bad}");
        }
    }
}
