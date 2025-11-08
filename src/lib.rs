use proc_macro::TokenStream;
use syn::{parse_macro_input, DeriveInput};

use crate::process::{auto_debug, auto_deref, enum_from, enum_from_darling};

mod process;

#[proc_macro_derive(EnumFrom)]
pub fn proc_enum_from(input: TokenStream) -> TokenStream {
    let derive_input = parse_macro_input!(input as DeriveInput);
    println!("derive_input: {:#?}", derive_input);
    enum_from::process_enum_from(derive_input).into()
}

#[proc_macro_derive(EnumFromDarling)]
pub fn proc_enum_from_darling(input: TokenStream) -> TokenStream {
    let derive_input = parse_macro_input!(input as DeriveInput);
    enum_from_darling::proc_enum_from_darling(derive_input).into()
}

#[proc_macro_derive(AutoDeref, attributes(deref))]
pub fn proc_auto_deref(input: TokenStream) -> TokenStream {
    let derive_input = syn::parse_macro_input!(input as DeriveInput);
    auto_deref::process_auto_deref(derive_input).into()
}
#[proc_macro_derive(AutoDebug, attributes(debug))]
pub fn proc_auto_debug(input: TokenStream) -> TokenStream {
    let derive_input = syn::parse_macro_input!(input as DeriveInput);
    auto_debug::process_auto_debug(derive_input).into()
}
