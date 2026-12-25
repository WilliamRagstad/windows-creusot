//! Parse the nested `extern_spec!` modules captured by the contract crate.
//! Both the property compiler and the independent consumer see this same AST.
use proc_macro2::Ident;
use syn::{
    ForeignItemFn, Result, Token, braced,
    parse::{Parse, ParseStream},
};

pub struct Declarations(pub Vec<(Vec<Ident>, ForeignItemFn)>);

impl Parse for Declarations {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut items = Self(Vec::new());
        items.collect(input, &mut Vec::new())?;
        if items.0.is_empty() {
            return Err(input.error("no external contracts"));
        }
        Ok(items)
    }
}

impl Declarations {
    fn collect(&mut self, input: ParseStream, path: &mut Vec<Ident>) -> Result<()> {
        while !input.is_empty() {
            if input.peek(Token![mod]) {
                input.parse::<Token![mod]>()?;
                path.push(input.parse()?);
                let body;
                braced!(body in input);
                self.collect(&body, path)?;
                path.pop();
            } else {
                self.0.push((path.clone(), input.parse()?));
            }
        }
        Ok(())
    }
}
