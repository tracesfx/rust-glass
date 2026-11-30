//! The Rust file that `Theme::to_rust_source` writes compiles and builds the
//! theme it was written from. `data/glass_theme.rs` is such a file; run the
//! tests with `UPDATE_EXPORT=1` to write it again.

#[rustfmt::skip]
#[path = "data/glass_theme.rs"]
mod glass_theme;

use rust_glass::{Color, Material, RoleOverrides, SurfaceRole, Theme};

fn material() -> Material {
    Material { blur: 2.5, refraction: 30.0, tint: Some(Color::TEAL.alpha(0.4)), ..Material::CLEAR }
}

fn theme() -> Theme {
    Theme {
        accent: Color::PINK,
        glass_tint: 0.2,
        increase_contrast: true,
        body_size: 15.0,
        regular: Material { blur: 3.5, light_range: (0.5, 0.97), ..Material::REGULAR },
        thick: Material { tint: Some(Color::rgba(0.2, 0.3, 0.123, 0.25)), ..Material::THICK },
        lens: Material::BLOB,
        roles: RoleOverrides::NONE
            .with(SurfaceRole::Toolbar, Material { blur: 3.0, rim: 0.9, ..Material::REGULAR })
            .with(SurfaceRole::Sheet, Material::CLEAR)
            .with(SurfaceRole::Lens, Material { liquidity: 0.8, ..Material::LENS }),
        ..Theme::default()
    }
}

#[test]
fn exported_file_builds_the_same_theme() {
    assert_eq!(glass_theme::material(), material());
    assert_eq!(glass_theme::theme(), theme());
}

#[test]
fn exported_file_is_current() {
    let source = theme().to_rust_source(Some(&material()));
    if std::env::var_os("UPDATE_EXPORT").is_some() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/glass_theme.rs");
        std::fs::write(path, &source).unwrap();
    }
    assert_eq!(source, include_str!("data/glass_theme.rs"), "run the tests with UPDATE_EXPORT=1");
}

#[test]
fn default_theme_exports_without_fields() {
    let source = Theme::default().to_rust_source(None);
    assert!(source.contains("pub fn theme() -> Theme {\n    Theme::default()\n}"), "{source}");
    assert!(!source.contains("fn material"), "{source}");
}
