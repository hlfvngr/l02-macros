use darling::{FromDeriveInput, FromField, FromMeta};
use proc_macro2::TokenStream;
use quote::quote;
use syn::DeriveInput;

#[allow(dead_code)]
#[derive(Debug, FromDeriveInput)]
#[darling(attributes(deref), supports(struct_named))]
struct AutoDerefStructInfo {
    ident: syn::Ident,
    generics: syn::Generics,
    data: darling::ast::Data<(), AutoDerefFieldsInfo>,
    #[darling(flatten)]
    meta: AutoDerefMeta,
}

#[allow(dead_code)]
#[derive(Debug, FromField)]
struct AutoDerefFieldsInfo {
    ident: Option<syn::Ident>,
    ty: syn::Type,
}

#[allow(dead_code)]
#[derive(Debug, FromMeta)]
struct AutoDerefMeta {
    field: String,
    mutable: bool,
}

pub fn process_auto_deref(derive_input: DeriveInput) -> TokenStream {
    let AutoDerefStructInfo {
        ident,
        generics,
        data,
        meta,
    } = AutoDerefStructInfo::from_derive_input(&derive_input)
        .unwrap_or_else(|e| panic!("Failed to parse derive input: {}", e));

    let fields = data.take_struct().unwrap();

    let fis = fields
        .into_iter()
        .filter(|x| x.ident.as_ref().unwrap().to_string() == meta.field)
        .collect::<Vec<AutoDerefFieldsInfo>>();

    if fis.is_empty() {
        return quote! {}.into();
    }

    let first = fis.get(0).unwrap();
    let f_ident = first.ident.as_ref().unwrap();
    let f_ty = &first.ty;

    let mut res = vec![];
    let a = quote! {
        impl #generics std::ops::Deref for #ident #generics {
            type Target = #f_ty;
            fn deref(&self) -> &Self::Target {
                 &self.#f_ident
            }
        }
    };
    res.push(a);

    if meta.mutable {
        let b = quote! {
            impl #generics std::ops::DerefMut for #ident #generics {
                fn deref_mut(&mut self) -> &mut Self::Target {
                    &mut self.#f_ident
                }
            }
        };
        res.push(b);
    }

    quote! {#(#res)*}
}
