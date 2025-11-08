use darling::{FromDeriveInput, FromField, FromVariant};
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput};

#[proc_macro_derive(EnumFrom)]
pub fn process_enum_from(input: TokenStream) -> TokenStream {
    // println!("input: {:#?}", input);

    let derive_input = parse_macro_input!(input as DeriveInput);

    println!("derive_input: {:#?}", derive_input);

    let enum_ident = derive_input.ident;
    let enum_generics = derive_input.generics;

    let data = match derive_input.data {
        Data::Enum(data) => data,
        _ => panic!("only support enum"),
    };

    let list = data
        .variants
        .iter()
        .map(|x| {
            let var_ident = &x.ident;
            match x.fields {
                syn::Fields::Unnamed(ref fields_unnamed) => {
                    if fields_unnamed.unnamed.len() == 1 {
                        let first = fields_unnamed.unnamed.first().unwrap();
                        let ty = &first.ty;
                        quote! {
                            impl #enum_generics From<#ty> for #enum_ident #enum_generics {
                                fn from(value: #ty) -> Self {
                                    #enum_ident::#var_ident(value)
                                }
                            }
                        }
                    } else {
                        quote! {}
                    }
                }
                _ => quote! {},
            }
        })
        .collect::<Vec<_>>();

    quote! {
        #(#list)*
    }
    .into()
}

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

#[proc_macro_derive(EnumFromDarling)]
pub fn process_enum_from_darling(input: TokenStream) -> TokenStream {
    // println!("input: {:#?}", input);

    let derive_input = parse_macro_input!(input as DeriveInput);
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
    .into()
}
