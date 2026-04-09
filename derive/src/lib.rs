use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields};

/// Derive the `Extract` trait for a struct or enum.
///
/// Generates a `repair_schema()` method that returns field/variant names
/// for fuzzy repair during deserialization.
#[proc_macro_derive(Extract, attributes(extract, serde))]
pub fn derive_extract(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let schema_body = match &input.data {
        Data::Struct(data) => generate_struct_schema(&input, data),
        Data::Enum(data) => generate_enum_schema(&input, data),
        Data::Union(_) => {
            return syn::Error::new_spanned(&input, "Extract cannot be derived for unions")
                .to_compile_error()
                .into();
        }
    };

    let expanded = quote! {
        impl #impl_generics llm_extract::Extract for #name #ty_generics #where_clause {
            fn repair_schema() -> llm_extract::RepairSchema {
                #schema_body
            }
        }
    };

    expanded.into()
}

fn generate_struct_schema(input: &DeriveInput, data: &syn::DataStruct) -> proc_macro2::TokenStream {
    let fields = match &data.fields {
        Fields::Named(named) => &named.named,
        _ => {
            return syn::Error::new_spanned(input, "Extract only supports named fields")
                .to_compile_error();
        }
    };

    let field_defs: Vec<proc_macro2::TokenStream> = fields
        .iter()
        .map(|field| {
            let field_name = field.ident.as_ref().expect("named field");
            let json_name =
                get_serde_rename_from_attrs(&field.attrs).unwrap_or_else(|| field_name.to_string());
            let repair = get_extract_bool_attr(&field.attrs, "repair").unwrap_or(true);
            let similarity = get_extract_float_attr(&field.attrs, "similarity");
            let aliases = get_extract_string_list_attr(&field.attrs, "aliases");

            let field_ty = &field.ty;
            let nested = get_extract_bool_attr(&field.attrs, "nested").unwrap_or(false);
            let json_name_lit = &json_name;
            let repair_lit = repair;
            let similarity_expr = match similarity {
                Some(v) => quote! { Some(#v) },
                None => quote! { None },
            };
            let aliases_expr = if aliases.is_empty() {
                quote! { &[] }
            } else {
                let alias_lits: Vec<_> = aliases.iter().map(|a| quote! { #a }).collect();
                quote! { &[#(#alias_lits),*] }
            };
            let child_schema_expr = if nested {
                quote! { Some(<#field_ty as llm_extract::Extract>::repair_schema) }
            } else {
                quote! { None }
            };

            quote! {
                llm_extract::FieldDef {
                    name: #json_name_lit,
                    repair: #repair_lit,
                    similarity: #similarity_expr,
                    aliases: #aliases_expr,
                    child_schema: #child_schema_expr,
                }
            }
        })
        .collect();

    quote! {
        llm_extract::RepairSchema {
            kind: llm_extract::SchemaKind::Struct(llm_extract::StructSchema {
                fields: &[#(#field_defs),*],
            }),
        }
    }
}

fn generate_enum_schema(input: &DeriveInput, data: &syn::DataEnum) -> proc_macro2::TokenStream {
    let tag_field =
        get_extract_string_attr(&input.attrs, "tag").unwrap_or_else(|| "type".to_string());

    let variant_names: Vec<String> = data
        .variants
        .iter()
        .map(|v| get_serde_rename_from_attrs(&v.attrs).unwrap_or_else(|| v.ident.to_string()))
        .collect();

    let tag_lit = &tag_field;
    let variant_lits: Vec<_> = variant_names.iter().map(|v| quote! { #v }).collect();

    quote! {
        llm_extract::RepairSchema {
            kind: llm_extract::SchemaKind::TaggedEnum(llm_extract::TaggedEnumDef {
                tag_field: #tag_lit,
                variants: &[#(#variant_lits),*],
            }),
        }
    }
}

// ---------------------------------------------------------------------------
// Attribute parsing helpers (syn 2.x API)
// ---------------------------------------------------------------------------

fn get_serde_rename_from_attrs(attrs: &[syn::Attribute]) -> Option<String> {
    for attr in attrs {
        if !attr.path().is_ident("serde") {
            continue;
        }
        let mut rename = None;
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("rename") {
                let value = meta.value()?;
                let s: syn::LitStr = value.parse()?;
                rename = Some(s.value());
            }
            Ok(())
        });
        if rename.is_some() {
            return rename;
        }
    }
    None
}

fn get_extract_bool_attr(attrs: &[syn::Attribute], name: &str) -> Option<bool> {
    for attr in attrs {
        if !attr.path().is_ident("extract") {
            continue;
        }
        let mut result = None;
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident(name) {
                let value = meta.value()?;
                let lit: syn::LitBool = value.parse()?;
                result = Some(lit.value());
            }
            Ok(())
        });
        if result.is_some() {
            return result;
        }
    }
    None
}

fn get_extract_float_attr(attrs: &[syn::Attribute], name: &str) -> Option<f64> {
    for attr in attrs {
        if !attr.path().is_ident("extract") {
            continue;
        }
        let mut result = None;
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident(name) {
                let value = meta.value()?;
                let lit: syn::LitFloat = value.parse()?;
                result = lit.base10_parse::<f64>().ok();
            }
            Ok(())
        });
        if result.is_some() {
            return result;
        }
    }
    None
}

fn get_extract_string_attr(attrs: &[syn::Attribute], name: &str) -> Option<String> {
    for attr in attrs {
        if !attr.path().is_ident("extract") {
            continue;
        }
        let mut result = None;
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident(name) {
                let value = meta.value()?;
                let s: syn::LitStr = value.parse()?;
                result = Some(s.value());
            }
            Ok(())
        });
        if result.is_some() {
            return result;
        }
    }
    None
}

fn get_extract_string_list_attr(attrs: &[syn::Attribute], name: &str) -> Vec<String> {
    for attr in attrs {
        if !attr.path().is_ident("extract") {
            continue;
        }
        // Parse: #[extract(aliases = ["a", "b"])]
        // This is tricky with parse_nested_meta. We'll parse it as a meta list.
        let mut result = Vec::new();
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident(name) {
                let value = meta.value()?;
                // Parse as a bracketed list of string literals
                let content;
                syn::bracketed!(content in value);
                while !content.is_empty() {
                    let s: syn::LitStr = content.parse()?;
                    result.push(s.value());
                    if !content.is_empty() {
                        let _: syn::Token![,] = content.parse()?;
                    }
                }
            }
            Ok(())
        });
        if !result.is_empty() {
            return result;
        }
    }
    Vec::new()
}
