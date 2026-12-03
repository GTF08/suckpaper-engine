use syn::{Attribute, ExprRange, LitStr};

#[derive(Default)]
pub struct FieldAttrs {
    pub skip: bool,
    pub range: Option<ExprRange>,
    pub ext: Option<LitStr>,
    pub inline: bool
}

impl FieldAttrs {
    pub fn parse(attrs: &[Attribute]) -> syn::Result<Self> {
        let mut res = Self::default();

        for attr in attrs {
            if !attr.path().is_ident("inspect") {
                continue;
            }

            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("skip") {
                    res.skip = true;
                    return Ok(());
                }
                if meta.path.is_ident("range") {
                    let value = meta.value()?;
                    res.range = Some(value.parse()?);
                    return Ok(());
                }
                if meta.path.is_ident("ext") {
                    let value = meta.value()?;
                    res.ext = Some(value.parse()?);
                    return Ok(());
                }
                if meta.path.is_ident("inline") {
                    res.inline = true;
                    return Ok(());
                }
                Err(meta.error("unsupported inspect attribute"))
            })?;
        }

        Ok(res)
    }
}

#[derive(Default)]
pub struct StructAttrs {
    pub transparent: bool,
}

impl StructAttrs {
    pub fn parse(attrs: &[Attribute]) -> syn::Result<Self> {
        let mut res = Self::default();
        for attr in attrs {
            if !attr.path().is_ident("inspect") {
                continue;
            }
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("transparent") {
                    res.transparent = true;
                    return Ok(());
                }
                Err(meta.error("unsupported inspect attribute"))
            })?;
        }
        Ok(res)
    }
}