//! Test only scalar OLE conversions whose Rust projection is a Result.
//! Neither pointer-based conversions nor COM object calls enter this adapter.
use super::{Contract, expr, postcondition, testability::Decision};
use pearlite_syn::Term;
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use syn::{BinOp, Error, Member, Pat, Result, Signature, parse_quote};

fn integer(code: &str) -> Option<Ident> {
    let name = match code {
        "I1" => "i8",
        "I2" => "i16",
        "I4" => "i32",
        "I8" => "i64",
        "UI1" => "u8",
        "UI2" => "u16",
        "UI4" => "u32",
        "UI8" => "u64",
        _ => return None,
    };
    Some(format_ident!("{name}"))
}

// Only guides coverage. All value and outcome assertions come from Pearlite.
fn contains_range(dst: &Ident, src: &Ident) -> bool {
    let limits = |id: &Ident| {
        let lo = expr::integer_literal(&parse_quote!(#id::MIN@)).unwrap();
        let hi = expr::integer_literal(&parse_quote!(#id::MAX@)).unwrap();
        (lo, hi)
    };
    let (a, b) = limits(dst);
    let (x, y) = limits(src);
    a <= x && y <= b
}

struct Monitor<'a> {
    output: Option<&'a Ident>,
    variant: bool,
    observed: bool,
}

impl Monitor<'_> {
    fn value(&mut self, t: &Term) -> Result<TokenStream> {
        if let Ok(n) = expr::integer_literal(t) {
            return Ok(quote!(#n));
        }
        let Term::View(v) = expr::peel(t) else {
            return Err(Error::new_spanned(t, "expected an integer view"));
        };
        let term = expr::peel(&v.term);
        if expr::name(term).is_some_and(|id| id == "x") {
            return Ok(quote!(i128::from(x)));
        }
        let y = self
            .output
            .ok_or_else(|| Error::new_spanned(t, "no output on error"))?;
        let output = if self.variant
            && matches!(term, Term::Field(f)
            if matches!(&f.member, Member::Unnamed(n) if n.index == 0) && expr::name(&f.base) == Some(y))
        {
            quote!(#y.0)
        } else if !self.variant && expr::name(term) == Some(y) {
            quote!(#y)
        } else {
            return Err(Error::new_spanned(t, "unsupported conversion result"));
        };
        self.observed = true;
        Ok(quote!(i128::from(#output)))
    }

    fn predicate(&mut self, t: &Term) -> Result<TokenStream> {
        let Term::Binary(b) = expr::peel(t) else {
            return Err(Error::new_spanned(t, "expected a comparison"));
        };
        let op = &b.op;
        let (l, r) = match op {
            BinOp::And(_) | BinOp::Or(_) => (self.predicate(&b.left)?, self.predicate(&b.right)?),
            BinOp::Eq(_)
            | BinOp::Ne(_)
            | BinOp::Lt(_)
            | BinOp::Le(_)
            | BinOp::Gt(_)
            | BinOp::Ge(_) => (self.value(&b.left)?, self.value(&b.right)?),
            _ => return Err(Error::new_spanned(t, "unsupported conversion operator")),
        };
        Ok(quote!((#l #op #r)))
    }
}

fn monitor(term: &Term, variant: bool) -> Result<TokenStream> {
    if let Term::Match(m) = expr::peel(term)
        && expr::name(&m.expr).is_some_and(|id| id == "result")
        && let [ok, err] = m.arms.as_slice()
        && ok.guard.is_none()
        && err.guard.is_none()
        && let Pat::TupleStruct(pat) = &ok.pat
        && pat.elems.len() == 1
        && let Pat::Ident(syn::PatIdent { ident: name, .. }) = &pat.elems[0]
        && name != "x"
        && name != "result"
        && ok.pat == parse_quote!(Ok(#name))
        && err.pat == parse_quote!(Err(_))
    {
        let mut compiler = Monitor {
            output: Some(name),
            variant,
            observed: false,
        };
        let predicate = compiler.predicate(&ok.body)?;
        if compiler.observed {
            // Err has no payload binding. Reject references to the Ok pattern here.
            compiler.output = None;
            let failure = match expr::peel(&err.body) {
                Term::Lit(l) if matches!(&l.lit, syn::Lit::Bool(_)) => quote!(#l),
                other => compiler.predicate(other)?,
            };
            return Ok(quote!(match result { Ok(#name) => #predicate, Err(_) => #failure }));
        }
    }
    Err(Error::new_spanned(
        term,
        "expected an exhaustive Result match observing the output",
    ))
}

pub struct Adapter {
    src: Ident,
    dst: Ident,
    variant: bool,
}

// Check the original namespace and the full signature. A Result return alone
// never authorizes invocation, even if the contract matches the monitor.
pub fn adapter(path: &[Ident], sig: &Signature) -> Option<Adapter> {
    if !path
        .iter()
        .map(Ident::to_string)
        .eq(["windows", "Win32", "System", "Ole"])
    {
        return None;
    }
    let api = &sig.ident;
    let name = api.to_string();
    let (to, from) = name.strip_prefix("Var")?.split_once("From")?;
    let src = integer(from)?;
    let variant = to == "Bool";
    let dst = if variant {
        format_ident!("VARIANT_BOOL")
    } else {
        integer(to)?
    };
    (*sig == parse_quote!(unsafe fn #api(x: #src) -> WinResult<#dst>)).then_some(Adapter {
        src,
        dst,
        variant,
    })
}

impl Adapter {
    pub fn generate(self, api: &Ident, clauses: &Contract, decision: &mut Decision) -> TokenStream {
        // This backend samples the full domain. Never execute a narrower contract.
        if !clauses.requires.is_empty() {
            for i in 0..clauses.requires.len() {
                decision.unsupported("requires", i, "Automation samples the full integer domain");
            }
            return TokenStream::new();
        }
        let Self { src, dst, variant } = self;
        let checks = decision.checks(
            "automation",
            clauses.ensures.iter().map(|clause| {
                let (t, binder) = postcondition(clause)?;
                if binder.is_some_and(|id| id != "result") {
                    return Err(Error::new_spanned(
                        clause,
                        "Automation expects the default result binder",
                    ));
                }
                monitor(t, variant)
            }),
        );
        if checks.is_empty() {
            return TokenStream::new();
        }
        let indices = &decision.checked_ensures;
        let name = api.to_string();
        let test = format_ident!("check_{api}");
        let input = if src == "u64" {
            quote!(word)
        } else {
            quote!(word as #src)
        };
        // Each fallible range conversion must actually exercise both branches.
        let error_check = if !variant && !contains_range(&dst, &src) {
            quote!(assert!(errors.get() > 0, "{} never exercised its Err branch", #name);)
        } else {
            quote!()
        };
        quote! {
            #[test]
            #[allow(non_snake_case, unused_parens)]
            fn #test() {
                let successes = std::cell::Cell::new(0usize);
                let errors = std::cell::Cell::new(0usize);
                conversion_cases(#name, |word| {
                    let x = #input;
                    // Only the reviewed, by-value OLE conversion family can reach this call.
                    let result: windows::core::Result<#dst> = unsafe { windows::Win32::System::Ole::#api(x) };
                    let observed = if result.is_ok() { &successes } else { &errors };
                    observed.set(observed.get()+1);
                    #(
                        let holds = #checks;
                        proptest::prop_assert!(holds, "{}({:?}) violated ensures[{}]", #name, x, #indices);
                    )*
                    Ok(())
                });
                #error_check
                assert!(successes.get() > 0, "{} never exercised its Ok branch", #name);
            }
        }
    }
}
