use darling::{FromDeriveInput, FromField};
use proc_macro2::TokenStream;
use quote::quote;
use syn::DeriveInput;

#[derive(Debug, FromDeriveInput)]
#[darling(attributes(debug), supports(struct_named))]
struct AutoDebugStructInfo {
    ident: syn::Ident,
    generics: syn::Generics,
    data: darling::ast::Data<(), AutoDebugFieldsInfo>,
}

#[derive(Debug, FromField)]
#[darling(attributes(debug))]
struct AutoDebugFieldsInfo {
    #[darling(default)]
    skip: bool,
    ident: Option<syn::Ident>,
}

pub fn process_auto_debug(derive_input: DeriveInput) -> TokenStream {
    let AutoDebugStructInfo {
        ident,
        generics,
        data,
    } = AutoDebugStructInfo::from_derive_input(&derive_input)
        .unwrap_or_else(|e| panic!("Failed to parse derive input: {}", e));

    let fields = data
        .take_struct()
        .unwrap()
        .into_iter()
        .filter(|x| !x.skip)
        .map(|x| {
            let ident = x.ident.unwrap();
            quote! {stringify!(#ident), &self.#ident}
        })
        .collect::<Vec<TokenStream>>();

    quote! {
        impl ::core::fmt::Debug for #ident #generics {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
                ::core::fmt::Formatter::debug_struct(f, stringify!(#ident))
                 #(.field(#fields))*
                .finish()
            }
        }
    }
}
