//! A glass theme for rust-glass, written by `Theme::to_rust_source`.

use rust_glass::{Color, Material, RoleOverrides, SurfaceRole, Theme};

/// The material.
pub fn material() -> Material {
    Material {
        refraction: 30.0,
        blur: 2.5,
        tint: Some(Color::hex(0x30B0C7).alpha(0.4)),
        ..Material::CLEAR
    }
}

/// The theme.
pub fn theme() -> Theme {
    Theme {
        accent: Color::hex(0xFF2D6F),
        glass_tint: 0.2,
        increase_contrast: true,
        body_size: 15.0,
        regular: Material {
            blur: 3.5,
            light_range: (0.5, 0.97),
            ..Material::REGULAR
        },
        thick: Material {
            tint: Some(Color::rgba(0.2, 0.3, 0.123, 0.25)),
            ..Material::THICK
        },
        lens: Material::BLOB,
        roles: RoleOverrides::NONE
            .with(SurfaceRole::Toolbar, Material {
                blur: 3.0,
                rim: 0.9,
                ..Material::REGULAR
            })
            .with(SurfaceRole::Sheet, Material::CLEAR)
            .with(SurfaceRole::Lens, Material {
                liquidity: 0.8,
                ..Material::LENS
            }),
        ..Theme::default()
    }
}
