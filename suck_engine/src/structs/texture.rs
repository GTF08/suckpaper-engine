use std::path::PathBuf;

use suck_engine_derive::Inspect;

#[derive(Debug, Clone, Default, Inspect)]
pub struct Texture {
    pub name: String,
    #[inspect(ext = "png,jpg,jpeg")]
    pub path: Option<PathBuf>,
}

impl Texture {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            path: None,
        }
    }
}