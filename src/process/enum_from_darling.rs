use darling::{FromDeriveInput, FromField, FromVariant};
use proc_macro2::TokenStream;
use quote::quote;
use syn::DeriveInput;

#[derive(Debug, FromDeriveInput)]
struct EnumInfo {
    ident: syn::Ident,
    generics: syn::Generics,
    data: darling::ast::Data<VarInfo, ()>,
}

#[derive(Debug, FromVariant)]
struct VarInfo {
    ident: syn::Ident,
    fields: darling::ast::Fields<FieldInfo>,
}

#[derive(Debug, FromField)]
struct FieldInfo {
    ty: syn::Type,
}

pub fn proc_enum_from_darling(derive_input: DeriveInput) -> TokenStream {
    let enum_info = match EnumInfo::from_derive_input(&derive_input) {
        Ok(ei) => ei,
        Err(_e) => panic!("parse derive input error"),
    };

    if !enum_info.data.is_enum() {
        panic!("only support enum type");
    }

    let ei_ident = enum_info.ident;
    let ei_generics = enum_info.generics;

    let list = enum_info.data.map_enum_variants(|vi| {
        let v_ident = vi.ident;
        if vi.fields.len() != 1 {
            return quote! {};
        }
        match vi.fields.style {
            darling::ast::Style::Tuple => {
                let a = vi.fields.map(|x| {
                    let ty = x.ty;
                    quote! {
                        impl #ei_generics From<#ty> for #ei_ident #ei_generics {
                            fn from(value: #ty) -> Self {
                                #ei_ident::#v_ident(value)
                            }
                        }
                    }
                });
                a.fields.first().unwrap().to_owned()
            }
            _ => quote! {},
        }
    });

    let list = list.take_enum().unwrap();

    quote! {
        #(#list)*
    }
}
