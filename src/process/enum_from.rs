use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput};

pub fn process_enum_from(derive_input: DeriveInput) -> TokenStream {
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
}
