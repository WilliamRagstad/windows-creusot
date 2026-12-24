//! Executable subset of Pearlite. Only validated operations reach generated Rust.
use std::collections::BTreeMap;

use pearlite_syn::{Term, TermArm, TermMatch};
use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::{BinOp, Error, Lit, Member, Pat, Result, UnOp};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    U32,
    I32,
    Flags,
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
    Integer,
    Boolean,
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

    fn expression(&self, t: &Term) -> Result<(Sort, TokenStream)> {
        use Sort::{Boolean, Integer};
        let t = peel(t);
        match t {
            Term::Impl(i) => {
                let hyp = self.predicate(&i.hyp)?;
                let cons = self.predicate(&i.cons)?;
                Ok((Boolean, quote!(!(#hyp) || (#cons))))
            }
            Term::Binary(b) => {
                let op = &b.op;
                let (l, left) = self.expression(&b.left)?;
                let (r, right) = self.expression(&b.right)?;
                match op {
                    BinOp::Eq(_) | BinOp::Ne(_) if l != r => {
                        return Err(Error::new_spanned(t, "equality requires like types"));
                    }
                    BinOp::Eq(_) | BinOp::Ne(_) => {}
                    BinOp::And(_) | BinOp::Or(_) => {
                        if l != Boolean || r != Boolean {
                            return Err(Error::new_spanned(t, "expected two boolean operands"));
                        }
                    }
                    BinOp::Lt(_) | BinOp::Le(_) | BinOp::Gt(_) | BinOp::Ge(_) => {
                        if l != Integer || r != Integer {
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
                Ok((Boolean, quote!((#left) #op (#right))))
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
                Ok((Integer, quote!(#value)))
            }
            Term::View(v) => {
                let id = match peel(&v.term) {
                    Term::Field(f) => {
                        let (id, kind) = self.variable(&f.base)?;
                        if kind != Kind::Flags
                            || !matches!(&f.member, Member::Unnamed(n) if n.index == 0)
                        {
                            return Err(Error::new_spanned(
                                f,
                                "only the .0 field of flags is supported",
                            ));
                        }
                        id
                    }
                    base => {
                        let (id, kind) = self.variable(base)?;
                        if !matches!(kind, Kind::U32 | Kind::I32) {
                            return Err(Error::new_spanned(
                                base,
                                "expected a scalar view, flags.0@ or a slice length",
                            ));
                        }
                        id
                    }
                };
                Ok((Integer, quote!(i128::from(#id))))
            }
            Term::MethodCall(_) => {
                let base =
                    length_of(t).ok_or_else(|| Error::new_spanned(t, "expected slice@.len()"))?;
                let (id, kind) = self.variable(base)?;
                if kind != Kind::Bytes {
                    return Err(Error::new_spanned(t, "expected a byte slice for .len()"));
                }
                Ok((Integer, quote!(#id.len() as i128)))
            }
            Term::Match(m) => {
                let (id, kind) = self.variable(&m.expr)?;
                if kind != Kind::Output || !is_capacity(m) {
                    return Err(Error::new_spanned(
                        m,
                        "expected match output { None => 0, Some(b) => (*b)@.len() }",
                    ));
                }
                Ok((Integer, quote!(#id.unwrap_or(0) as i128)))
            }
            _ => Err(Error::new_spanned(
                t,
                "unsupported Pearlite term in a runtime predicate",
            )),
        }
    }
}

// Integer views fit i128 on every Windows target. Restrict negation to a
// literal so no operation in the generated predicate can overflow.
pub(super) fn integer_literal(t: &Term) -> Result<i128> {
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
            ("flags".into(), Kind::Flags),
            ("src".into(), Kind::Bytes),
            ("dst".into(), Kind::Output),
        ]);
        let term = syn::parse2(input).expect("invalid Pearlite fixture");
        syn::parse2(lower(&term, &env, post)?)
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
            quote!(page@ + 1 == 3),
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
