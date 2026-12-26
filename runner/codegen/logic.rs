//! Compile calls to captured, open Pearlite definitions. The generated Rust
//! never calls a path supplied by a contract. Each call gets a fresh scope.
#[path = "utf8.rs"]
mod utf8;

use super::{Compiler, Kind, Sort, binding, integer_literal, name, peel, projected_integer};
use pearlite_syn::{QuantToken, Term, TermBlock, TermCall, TermMatch, TermQuant, TermStmt};
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use std::cell::Cell;
use std::collections::BTreeMap;
use syn::{BinOp, Error, FnArg, Pat, Result, ReturnType, Type, UnOp, parse_quote};
use windows_creusot::LogicDefinition;

type Value = (Sort, TokenStream);
const TRANSCODES: &str = "crate::models::utf8::transcodes";

pub(crate) struct Library<'a> {
    defs: &'a [LogicDefinition],
    index: BTreeMap<String, &'a LogicDefinition>,
}

impl<'a> Library<'a> {
    pub(crate) fn new(defs: &'a [LogicDefinition]) -> Result<Self> {
        let mut index = BTreeMap::new();
        for def in defs {
            let key = def
                .path
                .iter()
                .chain([&def.sig.ident])
                .map(Ident::to_string)
                .collect::<Vec<_>>()
                .join("::");
            if index.insert(key.clone(), def).is_some() {
                return Err(Error::new_spanned(
                    &def.sig,
                    format!("duplicate logic definition {key}"),
                ));
            }
        }
        Ok(Self { defs, index })
    }
}

#[derive(Default)]
pub(super) struct State {
    next: Cell<usize>,
    calls: Cell<usize>,
    pub(super) fallible: Cell<bool>,
}

#[derive(Clone, Default)]
pub(super) struct Scope {
    stack: Vec<String>,
    locals: BTreeMap<String, Value>,
    prophetic: bool,
}

impl Scope {
    fn insert(&mut self, id: &Ident, sort: Sort, alias: &Ident) {
        self.locals.insert(id.to_string(), (sort, quote!(#alias)));
    }
}

fn joined(left: Sort, right: Sort, node: &impl quote::ToTokens) -> Result<Sort> {
    match (left, right) {
        (Sort::Integer(a, b), Sort::Integer(c, d)) => Ok(Sort::Integer(a.min(c), b.max(d))),
        (a, b) if a == b => Ok(a),
        _ => Err(Error::new_spanned(node, "incompatible branch types")),
    }
}

fn compatible(sort: Sort, ty: &Type) -> bool {
    use Sort::*;
    let expected: Type = match sort {
        Integer(..) => parse_quote!(Int),
        Boolean => parse_quote!(bool),
        Native(Kind::Output) => parse_quote!(Option<&mut [u16]>),
        Native(Kind::WideOutput) => parse_quote!(&mut [u16]),
        Native(Kind::Bytes) => parse_quote!(&[u8]),
        Native(Kind::Status) => parse_quote!(NTSTATUS),
        Native(Kind::I8) => parse_quote!(i8),
        Native(Kind::U8) => parse_quote!(u8),
        Native(Kind::I32) => parse_quote!(i32),
        Native(Kind::U16) => parse_quote!(u16),
        Native(Kind::U32) => parse_quote!(u32),
        Native(Kind::Flags) => parse_quote!(MULTI_BYTE_TO_WIDE_CHAR_FLAGS),
        WideSeq => parse_quote!(Seq<u16>),
        ByteSeq => parse_quote!(Seq<u8>),
        InitialWide => return false,
    };
    *ty == expected
}

impl Compiler<'_> {
    fn fresh(&self) -> Ident {
        let n = self.state.next.get();
        self.state.next.set(n + 1);
        format_ident!("__wc_local{n}")
    }

    fn target(&self, call: &TermCall) -> Result<String> {
        let bad = || Error::new_spanned(call, "unsupported logic path or arguments");
        let Term::Path(f) = peel(&call.func) else {
            return Err(bad());
        };
        let path = &f.inner.path;
        if f.inner.qself.is_some()
            || !f.inner.attrs.is_empty()
            || path.leading_colon.is_some()
            || path.segments.iter().any(|s| !s.arguments.is_none())
            || call.args.iter().any(|a| !a.trigger.is_empty())
        {
            return Err(bad());
        }
        if let Some(id) = path.get_ident() {
            let scope = self.scope.as_ref().ok_or_else(bad)?;
            if scope.locals.contains_key(&id.to_string()) {
                return Err(bad());
            }
            let (module, _) = scope
                .stack
                .last()
                .unwrap()
                .rsplit_once("::")
                .ok_or_else(bad)?;
            return Ok(format!("{module}::{id}"));
        }
        Ok(path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect::<Vec<_>>()
            .join("::"))
    }

    // Only parameters are valid raw arguments at a call site. Inside a
    // definition names resolve solely to its own formal and local bindings.
    fn argument(&self, t: &Term) -> Result<Value> {
        if self.scope.is_none() && name(t).is_some() {
            let (id, kind) = self.variable(t)?;
            if self.result.is_some_and(|alias| id == alias) {
                return Err(Error::new_spanned(t, "use the integer view of the result"));
            }
            return Ok((Sort::Native(kind), quote!(#id)));
        }
        self.expression(t)
    }

    pub(super) fn logic_call(&self, call: &TermCall) -> Result<Value> {
        let path = self.target(call)?;
        let error = |why: &str| Error::new_spanned(call, format!("{path}: {why}"));
        let def = self
            .models
            .index
            .get(&path)
            .ok_or_else(|| error("unknown logic definition"))?;
        let sig = &def.sig;
        let mut scope = Scope::default();
        if let Some(parent) = &self.scope {
            scope.stack.clone_from(&parent.stack);
        }
        if scope.stack.contains(&path) {
            return Err(error("recursive logic call"));
        }
        // Bound both expansion depth and total work for acyclic call graphs.
        if scope.stack.len() >= 32 || self.state.calls.get() >= 256 {
            return Err(error("logic expansion budget exceeded"));
        }
        self.state.calls.set(self.state.calls.get() + 1);
        scope.stack.push(path.clone());
        let attrs = def
            .attrs
            .iter()
            .filter(|a| !a.path().is_ident("doc"))
            .collect::<Vec<_>>();
        let [attr] = attrs.as_slice() else {
            return Err(error("additional logic obligations are proof-only"));
        };
        scope.prophetic = **attr == syn::parse_quote!(#[logic(open, prophetic)]);
        if scope.prophetic {
            if self.result.is_none() || self.scope.as_ref().is_some_and(|s| !s.prophetic) {
                return Err(error("prophetic value before observation"));
            }
        } else if **attr != syn::parse_quote!(#[logic(open)]) {
            return Err(error("expected an open logic function"));
        }
        if sig.generics != syn::Generics::default()
            || sig.unsafety.is_some()
            || sig.abi.is_some()
            || sig.constness.is_some()
            || sig.asyncness.is_some()
            || sig.variadic.is_some()
            || sig.inputs.len() != call.args.len()
        {
            return Err(error("unsupported signature or wrong arity"));
        }
        let mut bindings = TokenStream::new();
        let mut args = Vec::new();
        for (formal, actual) in sig.inputs.iter().zip(&call.args) {
            let FnArg::Typed(formal) = formal else {
                return Err(error("unsupported receiver"));
            };
            let id = binding(&formal.pat).ok_or_else(|| error("expected a simple formal"))?;
            let (sort, code) = self.argument(&actual.term)?;
            if !formal.attrs.is_empty()
                || !compatible(sort, &formal.ty)
                || scope.locals.contains_key(&id.to_string())
            {
                return Err(error("invalid logic argument"));
            }
            let fresh = self.fresh();
            bindings.extend(quote!(let #fresh = #code;));
            scope.insert(id, sort, &fresh);
            args.push(quote!(#fresh));
        }
        let body = def
            .body
            .as_ref()
            .ok_or_else(|| error("no executable Pearlite body"))?;
        let (sort, code) = if path == TRANSCODES {
            utf8::validate(self.models.defs)?;
            (
                Sort::Boolean,
                utf8::relation(args[0].clone(), args[1].clone()),
            )
        } else {
            let mut callee = self.clone();
            callee.scope = Some(scope);
            callee.expression(body).map_err(|e| error(&e.to_string()))?
        };
        if !matches!(&sig.output, ReturnType::Type(_, ty) if compatible(sort, ty)) {
            return Err(error("incompatible logic return type"));
        }
        Ok((sort, quote!({#bindings #code})))
    }

    fn block(&self, block: &TermBlock) -> Result<Value> {
        let mut local = self.clone();
        let mut bindings = TokenStream::new();
        let Some((TermStmt::Expr(last), before)) = block.stmts.split_last() else {
            return Err(Error::new_spanned(block, "expected a final expression"));
        };
        for stmt in before {
            let bad = || Error::new_spanned(block, "expected initialized let bindings");
            let TermStmt::Local(var) = stmt else {
                return Err(bad());
            };
            let id = binding(&var.pat).ok_or_else(bad)?;
            let (_, expr) = var.init.as_ref().ok_or_else(bad)?;
            let (sort, code) = local.expression(expr)?;
            let fresh = self.fresh();
            bindings.extend(quote!(let #fresh = #code;));
            local.scope.as_mut().unwrap().insert(id, sort, &fresh);
        }
        let (sort, last) = local.expression(last)?;
        Ok((sort, quote!({ #bindings #last })))
    }

    fn option_match(&self, m: &TermMatch) -> Result<Value> {
        let bad = || Error::new_spanned(m, "expected exhaustive None and Some(name) arms");
        let (Sort::Native(Kind::Output), value) = self.expression(&m.expr)? else {
            return Err(bad());
        };
        let [a, b] = m.arms.as_slice() else {
            return Err(bad());
        };
        let (none, some) = if a.pat == parse_quote!(None) {
            (a, b)
        } else {
            (b, a)
        };
        let Pat::TupleStruct(pat) = &some.pat else {
            return Err(bad());
        };
        let id = pat.elems.first().and_then(binding).ok_or_else(bad)?;
        if none.guard.is_some()
            || some.guard.is_some()
            || none.pat != parse_quote!(None)
            || some.pat != parse_quote!(Some(#id))
            || id == "None"
            || id == "Some"
        {
            return Err(bad());
        }
        let fresh = self.fresh();
        let mut inner = self.clone();
        inner
            .scope
            .as_mut()
            .unwrap()
            .insert(id, Sort::Native(Kind::WideOutput), &fresh);
        let (left, absent) = self.expression(&none.body)?;
        let (right, present) = inner.expression(&some.body)?;
        Ok((
            joined(left, right, m)?,
            quote!(match #value { None => #absent, Some(#fresh) => #present }),
        ))
    }

    fn view(&self, t: &Term) -> Result<Value> {
        use Sort::*;
        let bad = || Error::new_spanned(t, "unsupported model view");
        match peel(t) {
            Term::Final(f) if self.scope.as_ref().unwrap().prophetic => {
                let (Native(Kind::WideOutput), _) = self.expression(&f.term)? else {
                    return Err(bad());
                };
                Ok((WideSeq, quote!(__wc_units)))
            }
            Term::Unary(u) if matches!(u.op, UnOp::Deref(_)) => {
                let (Native(Kind::WideOutput), size) = self.expression(&u.expr)? else {
                    return Err(bad());
                };
                Ok((InitialWide, size))
            }
            Term::Index(i) => {
                let (sort, seq) = self.expression(&i.expr)?;
                let max = match sort {
                    WideSeq => i128::from(u16::MAX),
                    ByteSeq => i128::from(u8::MAX),
                    _ => return Err(bad()),
                };
                let (Integer(..), index) = self.expression(&i.index)? else {
                    return Err(bad());
                };
                self.state.fallible.set(true);
                Ok((
                    Integer(0, max),
                    quote!(i128::from(*(#seq).get(usize::try_from(#index).ok()?)?)),
                ))
            }
            Term::Field(f) if matches!(&f.member, syn::Member::Unnamed(n) if n.index == 0) => {
                let (Native(kind), v) = self.expression(&f.base)? else {
                    return Err(bad());
                };
                let range = match kind {
                    Kind::Status => Integer(i32::MIN.into(), i32::MAX.into()),
                    Kind::Flags => Integer(0, u32::MAX.into()),
                    _ => return Err(bad()),
                };
                Ok((range, quote!(i128::from(#v))))
            }
            _ => {
                let (Native(kind), v) = self.expression(t)? else {
                    return Err(bad());
                };
                let range = match kind {
                    Kind::Bytes => return Ok((ByteSeq, v)),
                    Kind::WideOutput => return Ok((InitialWide, v)),
                    Kind::I32 => Integer(i32::MIN.into(), i32::MAX.into()),
                    Kind::I8 => Integer(i8::MIN.into(), i8::MAX.into()),
                    Kind::U8 => Integer(0, u8::MAX.into()),
                    Kind::U16 => Integer(0, u16::MAX.into()),
                    Kind::U32 => Integer(0, u32::MAX.into()),
                    _ => return Err(bad()),
                };
                Ok((range, quote!(i128::from(#v))))
            }
        }
    }

    pub(super) fn logic_expr(&self, t: &Term) -> Result<Value> {
        use Sort::*;
        let bad = || Error::new_spanned(t, "unsupported expression in logic definition");
        match t {
            Term::Path(_) => {
                let id = name(t).ok_or_else(bad)?;
                self.scope
                    .as_ref()
                    .unwrap()
                    .locals
                    .get(&id.to_string())
                    .cloned()
                    .ok_or_else(|| Error::new_spanned(t, format!("unbound logic name {id}")))
            }
            Term::View(v) => {
                if let Some(n) = projected_integer(t) {
                    return Ok((Integer(n, n), quote!(#n)));
                }
                self.view(&v.term)
            }
            Term::Block(b) => self.block(b),
            Term::If(branch) => {
                let cond = self.predicate(&branch.cond)?;
                let (a, yes) = self.block(&branch.then_branch)?;
                let (_, other) = branch.else_branch.as_ref().ok_or_else(bad)?;
                let (b, no) = self.expression(other)?;
                // The then branch is already a block. Pearlite only permits a
                // block or another if-expression after else.
                if !matches!(other.as_ref(), Term::If(_) | Term::Block(_)) {
                    return Err(bad());
                }
                Ok((joined(a, b, t)?, quote!(if #cond #yes else #no)))
            }
            Term::Match(m) => self.option_match(m),
            Term::MethodCall(m) if m.turbofish.is_none() => {
                let (sort, seq) = self.expression(&m.receiver)?;
                if m.method == "len" && m.args.is_empty() {
                    let len = match sort {
                        ByteSeq | WideSeq => quote!((#seq).len()),
                        InitialWide => seq,
                        _ => return Err(bad()),
                    };
                    return Ok((Integer(0, u64::MAX.into()), quote!((#len) as i128)));
                }
                if m.method == "subsequence"
                    && m.args.len() == 2
                    && matches!(sort, ByteSeq | WideSeq)
                {
                    let (Integer(..), lo) = self.expression(&m.args[0])? else {
                        return Err(bad());
                    };
                    let (Integer(..), hi) = self.expression(&m.args[1])? else {
                        return Err(bad());
                    };
                    self.state.fallible.set(true);
                    return Ok((
                        sort,
                        quote!((#seq).get(usize::try_from(#lo).ok()?..usize::try_from(#hi).ok()?)?),
                    ));
                }
                Err(bad())
            }
            Term::Quant(q) => self.quantifier(q),
            _ => Err(bad()),
        }
    }

    fn quantifier(&self, q: &TermQuant) -> Result<Value> {
        let bad = || Error::new_spanned(q, "unsupported or unbounded quantifier");
        let Some(Pat::Type(typed)) = q.args.first() else {
            return Err(bad());
        };
        let id = binding(&typed.pat).ok_or_else(bad)?;
        if q.args.len() != 1 || !typed.attrs.is_empty() || !q.term.trigger.is_empty() {
            return Err(bad());
        }
        let mut inner = self.clone();
        let fresh = self.fresh();
        let scope = inner.scope.as_mut().unwrap();
        // Bounds and witness sources must be independent of the bound name.
        if scope.locals.contains_key(&id.to_string()) {
            return Err(bad());
        }
        let term = peel(&q.term.term);
        match q.quant_token {
            // forall<i: Int> 0 <= i && i < upper ==> predicate(i)
            QuantToken::Forall(_) if *typed.ty == parse_quote!(Int) => {
                let Term::Impl(imp) = term else {
                    return Err(bad());
                };
                let Term::Binary(and) = peel(&imp.hyp) else {
                    return Err(bad());
                };
                let (Term::Binary(lo), Term::Binary(hi)) = (peel(&and.left), peel(&and.right))
                else {
                    return Err(bad());
                };
                if !matches!(and.op, BinOp::And(_))
                    || !matches!(lo.op, BinOp::Le(_))
                    || integer_literal(&lo.left).ok() != Some(0)
                    || name(&lo.right) != Some(id)
                    || !matches!(hi.op, BinOp::Lt(_))
                    || name(&hi.left) != Some(id)
                {
                    return Err(bad());
                }
                let (Sort::Integer(_, max), upper) = self.expression(&hi.right)? else {
                    return Err(bad());
                };
                scope.insert(id, Sort::Integer(0, max.max(0)), &fresh);
                let check = inner.predicate(&imp.cons)?;
                let limit = super::super::bounds::MAX_ELEMENTS as i128;
                self.state.fallible.set(true);
                Ok((
                    Sort::Boolean,
                    quote!({
                        let __wc_end = #upper;
                        if __wc_end > #limit { return None; }
                        let mut __wc_all = true;
                        for #fresh in 0i128..__wc_end {
                            if !(#check) { __wc_all = false; break; }
                        }
                        __wc_all
                    }),
                ))
            }
            // exists<u: Seq<u16>> transcodes(src, u) && predicate(u), in either order.
            // Decode once, then evaluate the remaining conjunct on the unique witness.
            QuantToken::Exists(_) if *typed.ty == parse_quote!(Seq<u16>) => {
                let Term::Binary(and) = term else {
                    return Err(bad());
                };
                if !matches!(and.op, BinOp::And(_)) {
                    return Err(bad());
                }
                let (call, rest) = match (peel(&and.left), peel(&and.right)) {
                    (Term::Call(c), rest) if self.target(c)? == TRANSCODES => (c, rest),
                    (rest, Term::Call(c)) if self.target(c)? == TRANSCODES => (c, rest),
                    _ => return Err(bad()),
                };
                if call.args.len() != 2 || name(&call.args[1].term) != Some(id) {
                    return Err(bad());
                }
                let (Sort::ByteSeq, bytes) = self.expression(&call.args[0].term)? else {
                    return Err(bad());
                };
                utf8::validate(self.models.defs)?;
                let witness = utf8::witness(bytes);
                scope.insert(id, Sort::WideSeq, &fresh);
                let check = inner.predicate(rest)?;
                Ok((
                    Sort::Boolean,
                    quote!(match (#witness).as_deref() {
                        Some(#fresh) => #check,
                        None => false,
                    }),
                ))
            }
            _ => Err(bad()),
        }
    }
}

fn scalar_lemma(def: &LogicDefinition) -> bool {
    let sig = &def.sig;
    let scalar = |arg: &FnArg| match arg {
        FnArg::Typed(p) if p.attrs.is_empty() => {
            *p.ty == parse_quote!(Int) || *p.ty == parse_quote!(bool)
        }
        _ => false,
    };
    let allowed = |attr: &syn::Attribute| {
        let path = attr.path();
        path.is_ident("requires")
            || path.is_ident("ensures")
            || path.is_ident("doc")
            || *attr == parse_quote!(#[logic(open)])
            || *attr == parse_quote!(#[logic])
    };
    def.rust_body.stmts.is_empty()
        && sig.output == ReturnType::Default
        && sig.generics == syn::Generics::default()
        && !sig.inputs.is_empty()
        && sig.inputs.iter().all(scalar)
        && def.attrs.iter().any(|a| a.path().is_ident("ensures"))
        && def.attrs.iter().all(allowed)
}

// A bodyless scalar lemma already states a property to fuzz. Draw bounded
// mathematical integers and evaluate every assumption before any conclusion.
// No OS adapter or native function is involved in these standalone tests.
impl Library<'_> {
    pub(crate) fn lemma_tests(&self) -> Result<TokenStream> {
        let mut tests = TokenStream::new();
        for (path, def) in &self.index {
            let sig = &def.sig;
            if !scalar_lemma(def) {
                continue;
            }
            let mut scope = Scope {
                stack: vec![path.clone()],
                ..Scope::default()
            };
            let mut draws = vec![];
            let mut boundary_inputs = vec![];
            let mut aliases = vec![];
            let mut cases = 1usize;
            for (i, arg) in sig.inputs.iter().enumerate() {
                let FnArg::Typed(arg) = arg else {
                    unreachable!()
                };
                let id = binding(&arg.pat)
                    .ok_or_else(|| Error::new_spanned(arg, "expected a simple lemma parameter"))?;
                let alias = format_ident!("__wc_input{i}");
                let (sort, strategy) = if *arg.ty == parse_quote!(Int) {
                    boundary_inputs.push(quote! {
                        let #alias = [0i128, 1, 2, -1][__wc_case % 4];
                        let __wc_case = __wc_case / 4;
                    });
                    cases = (cases * 4).min(4096);
                    (
                        Sort::Integer(-32768, 32767),
                        quote!(proptest::prop_oneof![
                            4 => 0i128..=256i128,
                            3 => -4i128..=4i128,
                            1 => -32768i128..=32767i128
                        ]),
                    )
                } else {
                    boundary_inputs.push(quote! {
                        let #alias = __wc_case % 2 != 0;
                        let __wc_case = __wc_case / 2;
                    });
                    cases = (cases * 2).min(4096);
                    (Sort::Boolean, quote!(proptest::bool::ANY))
                };
                scope.insert(id, sort, &alias);
                draws.push(quote!(#alias in #strategy));
                aliases.push(alias);
            }
            let state = State::default();
            let compiler = Compiler {
                env: &BTreeMap::new(),
                result: None,
                models: self,
                scope: Some(scope),
                state: &state,
            };
            let mut assumptions = vec![];
            let mut assertions = vec![];
            let mut guards = vec![];
            let mut checks = vec![];
            for attr in &def.attrs {
                let assumption = attr.path().is_ident("requires");
                if !assumption && !attr.path().is_ident("ensures") {
                    continue;
                }
                let term: Term = if assumption {
                    attr.parse_args()?
                } else {
                    let pearlite_syn::EnsuresTerm::TermWithTriggers(post) = attr.parse_args()?
                    else {
                        return Err(Error::new_spanned(attr, "a lemma has no result to bind"));
                    };
                    *post.term
                };
                let code = compiler
                    .predicate(&term)
                    .map_err(|e| Error::new_spanned(attr, format!("{path}: {e}")))?;
                let clause = quote!(#term).to_string();
                if assumption {
                    guards.push(quote!(if !(#code) { continue; }));
                    assumptions.push(quote!(proptest::prop_assume!(#code, "{}", #clause);));
                } else {
                    checks.push(quote! {
                        assert!(#code, "{} failed for inputs {:?}", #clause,
                            [#(&#aliases as &dyn ::std::fmt::Debug),*]);
                    });
                    assertions.push(quote!(proptest::prop_assert!(#code, "{}", #clause);));
                }
            }
            if state.fallible.get() {
                return Err(Error::new_spanned(
                    sig,
                    "scalar lemma requires an unavailable observation",
                ));
            }
            let name = format_ident!("property_{}", path.replace("::", "_"));
            let boundaries = format_ident!("{name}_boundaries");
            // Random draws rarely hit equalities such as start + count == capacity.
            // Enumerate a bounded Cartesian product in parameter order as well.
            tests.extend(quote! {
                #[cfg(test)]
                #[test]
                fn #boundaries() {
                    for __wc_case in 0..#cases {
                        #(#boundary_inputs)*
                        #(#guards)*
                        #(#checks)*
                    }
                }

                #[cfg(test)]
                proptest::proptest! {
                    #![proptest_config(proptest::test_runner::Config {
                        cases: 256,
                        max_global_rejects: 131072,
                        rng_seed: proptest::test_runner::RngSeed::Fixed(42),
                        failure_persistence: None,
                        ..proptest::test_runner::Config::default()
                    })]
                    #[test]
                    fn #name(#(#draws),*) {
                        #(#assumptions)*
                        #(#assertions)*
                    }
                }
            });
        }
        Ok(tests)
    }
}
