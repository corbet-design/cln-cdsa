//! The check run on this repository: `cds loading --cdsa . --check`, from the same library.

#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    use cds::loading;
    use std::path::{Path, PathBuf};

    fn repository() -> PathBuf {
        let here = std::env::var_os("CARGO_MANIFEST_DIR").expect("run through cargo test");
        Path::new(&here).join("..")
    }

    #[test]
    fn loading_md_is_what_loading_toml_renders() {
        if let Err(refusal) = loading::check(&repository(), None) {
            panic!("{refusal}");
        }
    }
}
