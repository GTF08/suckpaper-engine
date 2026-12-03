use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, FieldsNamed, Visibility};
use crate::attrs::FieldAttrs;

fn format_label(ident: &str) -> String {
    ident
        .split('_')
        .filter(|s| !s.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn expand_inspect(input: DeriveInput) -> syn::Result<TokenStream> {
    let type_name = &input.ident;
    let struct_attrs = crate::attrs::StructAttrs::parse(&input.attrs)?;

    let body = match &input.data {
        Data::Struct(data) => expand_struct(&input, &data.fields, struct_attrs.transparent)?,
        Data::Enum(data) => expand_enum(data, struct_attrs.transparent)?,
        _ => return Err(syn::Error::new_spanned(&input, "Inspect supports only structs and enums")),
    };

    Ok(quote! {
        impl crate::editor::inspect::Inspect for #type_name {
            fn draw_inspector(&mut self, ui: &mut egui::Ui, label: &str, proj: &crate::project::Project) -> bool {
                let mut changed = false;
                #body
                changed
            }
        }
    })
}

fn expand_field_draw(field: &syn::Field, expr: TokenStream) -> syn::Result<Option<TokenStream>> {
    let attrs = FieldAttrs::parse(&field.attrs)?;
    if attrs.skip {
        return Ok(None);
    }

    let field_ident = field.ident.as_ref().unwrap();
    let label = format_label(&field_ident.to_string());

    let draw_call = if let Some(range) = attrs.range {
        quote! {
            changed |= crate::editor::inspect::InspectRange::draw_inspector_range(&mut #expr, ui, #label, #range);
        }
    } else if let Some(ext_lit) = attrs.ext {
        let exts: Vec<String> = ext_lit.value().split(',').map(|s| s.trim().to_string()).collect();
        quote! {
            changed |= crate::editor::inspect::draw_path_picker(ui, #label, &mut #expr, &[#(#exts),*]);
        }
    } else if attrs.inline {
        quote! {
            changed |= crate::editor::inspect::InspectInline::draw_inline(&mut #expr, ui, #label, proj);
        }
    } else {
        quote! {
            changed |= #expr.draw_inspector(ui, #label, proj);
        }
    };
    Ok(Some(draw_call))
}

fn expand_named_fields(fields: &FieldsNamed, check_public: bool) -> syn::Result<Vec<TokenStream>> {
    let mut field_draws = Vec::new();
    for field in &fields.named {
        if check_public && !matches!(field.vis, Visibility::Public(_)) {
            continue;
        }
        let field_ident = field.ident.as_ref().unwrap();
        let expr = if check_public {
            quote! { self.#field_ident }
        } else {
            quote! { *#field_ident }
        };
        if let Some(draw) = expand_field_draw(field, expr)? {
            field_draws.push(draw);
        }
    }
    Ok(field_draws)
}

fn expand_struct(input: &DeriveInput, fields: &Fields, transparent: bool) -> syn::Result<TokenStream> {
    let named = match fields {
        Fields::Named(f) => f,
        _ => return Err(syn::Error::new_spanned(input, "Inspect only supports named fields")),
    };

    let field_draws = expand_named_fields(named, true)?;

    if transparent {
        Ok(quote! { #(#field_draws)* })
    } else {
        Ok(quote! {
            if label.is_empty() {
                #(#field_draws)*
            } else {
                egui::CollapsingHeader::new(label)
                    .default_open(true)
                    .show(ui, |ui| { #(#field_draws)* });
            }
        })
    }
}

fn expand_enum(data: &syn::DataEnum, transparent: bool) -> syn::Result<TokenStream> {
    let mut current_arms = Vec::new();
    let mut combo_items = Vec::new();
    let mut value_arms = Vec::new();
    let mut transparent_arms = Vec::new();
    let mut has_data = false;

    for variant in &data.variants {
        let v_ident = &variant.ident;
        let v_name = v_ident.to_string();

        match &variant.fields {
            Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                has_data = true;
                current_arms.push(quote! { Self::#v_ident(_) => #v_name, });
                combo_items.push(quote! {
                    if ui.selectable_label(matches!(self, Self::#v_ident(_)), #v_name).clicked() {
                        *self = Self::#v_ident(Default::default());
                        changed = true;
                    }
                });
                value_arms.push(quote! {
                    Self::#v_ident(inner) => {
                        let inner_label = if label.is_empty() { "Value" } else { label };
                        changed |= inner.draw_inspector(ui, inner_label, proj);
                    }
                });
                transparent_arms.push(quote! {
                    Self::#v_ident(inner) => {
                        changed |= inner.draw_inspector(ui, "", proj);
                    }
                });
            }
            Fields::Named(fields) => {
                has_data = true;
                let idents: Vec<_> = fields.named.iter().map(|f| f.ident.as_ref().unwrap()).collect();
                let draws = expand_named_fields(fields, false)?;

                current_arms.push(quote! { Self::#v_ident { .. } => #v_name, });
                combo_items.push(quote! {
                    if ui.selectable_label(matches!(self, Self::#v_ident { .. }), #v_name).clicked() {
                        *self = Self::#v_ident { #(#idents: Default::default()),* };
                        changed = true;
                    }
                });
                value_arms.push(quote! {
                    Self::#v_ident { #(#idents),* } => {
                        #(#draws)*
                    }
                });
                transparent_arms.push(quote! {
                    Self::#v_ident { #(#idents),* } => {
                        #(#draws)*
                    }
                });
            }
            Fields::Unit => {
                current_arms.push(quote! { Self::#v_ident => #v_name, });
                combo_items.push(quote! {
                    if ui.selectable_label(matches!(self, Self::#v_ident), #v_name).clicked() {
                        *self = Self::#v_ident;
                        changed = true;
                    }
                });
                value_arms.push(quote! { Self::#v_ident => {} });
                transparent_arms.push(quote! { Self::#v_ident => {} });
            }
            _ => return Err(syn::Error::new_spanned(variant, "Inspect enum supports unit, 1-tuple, or named variants")),
        }
    }

    if transparent {
        Ok(quote! { match self { #(#transparent_arms)* } })
    } else {
        let combo_label = if has_data {
            quote! { ui.label("Type"); }
        } else {
            quote! {
                if !label.is_empty() {
                    ui.label(label);
                }
            }
        };

        Ok(quote! {
            ui.horizontal(|ui| {
                #combo_label
                let current_text = match self { #(#current_arms)* };
                egui::ComboBox::from_id_salt(ui.next_auto_id())
                    .selected_text(current_text)
                    .show_ui(ui, |ui| {
                        #(#combo_items)*
                    });
            });
            match self { #(#value_arms)* }
        })
    }
}
