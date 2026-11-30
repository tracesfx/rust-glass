//! Themes as data: the fields that differ from a base, theme files through
//! serde, and Rust source for themes and materials.
//!
//! Every field of [`Material`] and the plain fields of [`Theme`] are listed
//! once, in the macros below. A partial value holds `Some` for each field
//! that differs from its base. Theme files and Rust source both write only
//! those, so they stay short.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::color::Color;
use crate::material::Material;
use crate::platform::{ButtonOrder, Idiom, Platform};
use crate::theme::{Preset, SurfaceRole, Theme};

/// A field value that can be written as Rust source.
pub(crate) trait Value: Copy + PartialEq {
    fn rust(&self, out: &mut String);
}

impl Value for f32 {
    fn rust(&self, out: &mut String) {
        write_f32(*self, out);
    }
}

impl Value for bool {
    fn rust(&self, out: &mut String) {
        out.push_str(if *self { "true" } else { "false" });
    }
}

impl Value for (f32, f32) {
    fn rust(&self, out: &mut String) {
        out.push('(');
        write_f32(self.0, out);
        out.push_str(", ");
        write_f32(self.1, out);
        out.push(')');
    }
}

impl Value for Color {
    fn rust(&self, out: &mut String) {
        let c = *self;
        let rgb = Color::hex(c.to_hex());
        if rgb.r == c.r && rgb.g == c.g && rgb.b == c.b {
            let _ = write!(out, "Color::hex(0x{:06X})", c.to_hex());
            if c.a != 1.0 {
                out.push_str(".alpha(");
                write_f32(c.a, out);
                out.push(')');
            }
        } else {
            out.push_str("Color::rgba(");
            for (i, v) in c.to_array().into_iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_f32(v, out);
            }
            out.push(')');
        }
    }
}

impl Value for Option<Color> {
    fn rust(&self, out: &mut String) {
        match self {
            Some(c) => {
                out.push_str("Some(");
                c.rust(out);
                out.push(')');
            }
            None => out.push_str("None"),
        }
    }
}

/// A unit enum whose variants theme files write as names, and Rust source as
/// paths.
pub(crate) trait Named: Copy + PartialEq + Sized + 'static {
    /// The type name in Rust source.
    const TYPE: &'static str;
    /// Every variant with its name in theme files and in Rust source.
    const ALL: &'static [(Self, &'static str, &'static str)];
    #[cfg(feature = "serde")]
    fn file_name(self) -> &'static str {
        Self::ALL.iter().find(|v| v.0 == self).map_or("", |v| v.1)
    }
    #[cfg(feature = "serde")]
    fn from_file_name(name: &str) -> Option<Self> {
        Self::ALL.iter().find(|v| v.1 == name).map(|v| v.0)
    }
}

impl Named for Platform {
    const TYPE: &'static str = "Platform";
    const ALL: &'static [(Self, &'static str, &'static str)] = &[
        (Platform::Windows, "windows", "Windows"),
        (Platform::MacOs, "macos", "MacOs"),
        (Platform::Linux, "linux", "Linux"),
    ];
}

impl Named for Idiom {
    const TYPE: &'static str = "Idiom";
    const ALL: &'static [(Self, &'static str, &'static str)] =
        &[(Idiom::Desktop, "desktop", "Desktop"), (Idiom::Touch, "touch", "Touch")];
}

impl Named for ButtonOrder {
    const TYPE: &'static str = "ButtonOrder";
    const ALL: &'static [(Self, &'static str, &'static str)] = &[
        (ButtonOrder::PrimaryFirst, "primary_first", "PrimaryFirst"),
        (ButtonOrder::PrimaryLast, "primary_last", "PrimaryLast"),
    ];
}

macro_rules! named_value {
    ($($t:ty),*) => {$(
        impl Value for $t {
            fn rust(&self, out: &mut String) {
                let variant = Self::ALL.iter().find(|v| v.0 == *self).map_or("", |v| v.2);
                let _ = write!(out, "{}::{variant}", <$t as Named>::TYPE);
            }
        }
    )*};
}
named_value!(Platform, Idiom, ButtonOrder);

/// Writes a float as a Rust literal of type `f32`.
fn write_f32(v: f32, out: &mut String) {
    if v.is_nan() {
        out.push_str("f32::NAN");
    } else if v.is_infinite() {
        out.push_str(if v > 0.0 { "f32::INFINITY" } else { "f32::NEG_INFINITY" });
    } else {
        // Debug writes the shortest form that reads back as the same value,
        // and always with a decimal point or an exponent.
        let _ = write!(out, "{v:?}");
    }
}

/// Calls `$then!` with every field of [`Material`] and its type.
macro_rules! material_fields {
    ($then:ident) => {
        $then! {
            refraction: f32,
            depth: f32,
            outer_refraction: f32,
            outer_depth: f32,
            pinch: f32,
            pinch_width: f32,
            sideways: f32,
            dispersion: f32,
            corner_dispersion: f32,
            blur: f32,
            magnify: f32,
            light_range: (f32, f32),
            dark_range: (f32, f32),
            saturation: f32,
            rim: f32,
            rim_width: f32,
            rim_base: f32,
            dark_edge: f32,
            edge_sides: f32,
            light_spill: f32,
            inner_glow: f32,
            inner_shadow: f32,
            shadow: f32,
            shadow_radius: f32,
            shadow_y: f32,
            shadow_tint: f32,
            tint: Option<Color>,
            tint_follow: f32,
            glass_tint_response: f32,
            liquidity: f32,
        }
    };
}

/// Calls `$then!` with every plain field of [`Theme`] and its type: all but
/// the materials.
macro_rules! theme_fields {
    ($then:ident) => {
        $then! {
            dark: bool,
            accent: Color,
            glass_tint: f32,
            adaptive: bool,
            reduce_transparency: bool,
            reduce_motion: bool,
            increase_contrast: bool,
            platform: Platform,
            idiom: Idiom,
            button_order: ButtonOrder,
            long_press: f32,
            control_height: f32,
            spacing: f32,
            body_size: f32,
            caption_size: f32,
            title_size: f32,
        }
    };
}

macro_rules! material_patch {
    ($($field:ident: $ty:ty,)*) => {
        /// The fields of a [`Material`] that differ from a base material.
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        #[cfg_attr(
            feature = "serde",
            derive(serde::Serialize, serde::Deserialize),
            serde(default, deny_unknown_fields)
        )]
        pub(crate) struct MaterialPatch {
            $(
                #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none", with = "short"))]
                $field: Option<$ty>,
            )*
        }

        impl MaterialPatch {
            /// The fields of `m` that differ from `base`.
            pub(crate) fn diff(base: &Material, m: &Material) -> Self {
                Self { $($field: (m.$field != base.$field).then_some(m.$field),)* }
            }
            /// `base` with the fields of the patch put in.
            pub(crate) fn apply(&self, base: &Material) -> Material {
                Material { $($field: self.$field.unwrap_or(base.$field),)* }
            }
            /// The number of fields the patch sets.
            pub(crate) fn len(&self) -> usize {
                0 $(+ self.$field.is_some() as usize)*
            }
            /// Writes `field: value,` for each field, one per line.
            fn rust_fields(&self, indent: &str, out: &mut String) {
                $(
                    if let Some(v) = self.$field {
                        out.push_str(indent);
                        out.push_str(concat!(stringify!($field), ": "));
                        v.rust(out);
                        out.push_str(",\n");
                    }
                )*
            }
        }
    };
}
material_fields!(material_patch);

macro_rules! theme_file {
    ($($field:ident: $ty:ty,)*) => {
        /// A [`Theme`] as theme files write it: the fields that differ from
        /// [`Theme::default`]. Preset materials are written as their
        /// difference from the constant they default to, and role materials as
        /// their difference from the preset field they start from.
        #[derive(Clone, Debug, Default, PartialEq)]
        #[cfg_attr(
            feature = "serde",
            derive(serde::Serialize, serde::Deserialize),
            serde(default, deny_unknown_fields)
        )]
        pub(crate) struct ThemeFile {
            $(
                #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none", with = "short"))]
                $field: Option<$ty>,
            )*
            #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
            regular: Option<MaterialPatch>,
            #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
            clear: Option<MaterialPatch>,
            #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
            thick: Option<MaterialPatch>,
            #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
            lens: Option<MaterialPatch>,
            #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
            blob: Option<MaterialPatch>,
            #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
            blob_labels: Option<MaterialPatch>,
            #[cfg_attr(feature = "serde", serde(skip_serializing_if = "BTreeMap::is_empty"))]
            roles: BTreeMap<String, MaterialPatch>,
        }

        impl ThemeFile {
            fn preset(&self, preset: Preset) -> &Option<MaterialPatch> {
                match preset {
                    Preset::Regular => &self.regular,
                    Preset::Clear => &self.clear,
                    Preset::Thick => &self.thick,
                    Preset::Lens => &self.lens,
                    Preset::Blob => &self.blob,
                    Preset::BlobLabels => &self.blob_labels,
                }
            }
            fn preset_mut(&mut self, preset: Preset) -> &mut Option<MaterialPatch> {
                match preset {
                    Preset::Regular => &mut self.regular,
                    Preset::Clear => &mut self.clear,
                    Preset::Thick => &mut self.thick,
                    Preset::Lens => &mut self.lens,
                    Preset::Blob => &mut self.blob,
                    Preset::BlobLabels => &mut self.blob_labels,
                }
            }
        }

        impl From<Theme> for ThemeFile {
            fn from(theme: Theme) -> Self {
                let base = Theme::default();
                let mut file = ThemeFile {
                    $($field: (theme.$field != base.$field).then_some(theme.$field),)*
                    ..Default::default()
                };
                for p in Preset::ALL {
                    let patch = MaterialPatch::diff(&p.constant().1, theme.preset(p));
                    *file.preset_mut(p) = (patch.len() > 0).then_some(patch);
                }
                for (role, m) in theme.roles.iter() {
                    file.roles.insert(role.name().into(), MaterialPatch::diff(&theme.preset_for(role), m));
                }
                file
            }
        }

        impl TryFrom<ThemeFile> for Theme {
            type Error = String;
            fn try_from(file: ThemeFile) -> Result<Self, String> {
                let mut theme = Theme::default();
                $(
                    if let Some(v) = file.$field {
                        theme.$field = v;
                    }
                )*
                for p in Preset::ALL {
                    if let Some(patch) = file.preset(p) {
                        let m = patch.apply(&p.constant().1);
                        match p {
                            Preset::Regular => theme.regular = m,
                            Preset::Clear => theme.clear = m,
                            Preset::Thick => theme.thick = m,
                            Preset::Lens => theme.lens = m,
                            Preset::Blob => theme.blob = m,
                            Preset::BlobLabels => theme.blob_labels = m,
                        }
                    }
                }
                for (name, patch) in &file.roles {
                    let Some(role) = SurfaceRole::from_name(name) else {
                        let names: Vec<_> = SurfaceRole::ALL.iter().map(|r| r.name()).collect();
                        return Err(format!("unknown surface role `{name}`, expected one of {}", names.join(", ")));
                    };
                    let m = patch.apply(&theme.preset_for(role));
                    theme.roles.set(role, m);
                }
                Ok(theme)
            }
        }

        /// Writes the plain fields of `theme` that differ from the default.
        fn rust_theme_fields(theme: &Theme, indent: &str, out: &mut String) {
            let base = Theme::default();
            $(
                if theme.$field != base.$field {
                    out.push_str(indent);
                    out.push_str(concat!(stringify!($field), ": "));
                    theme.$field.rust(out);
                    out.push_str(",\n");
                }
            )*
        }
    };
}
theme_fields!(theme_file);

impl From<MaterialPatch> for Material {
    fn from(patch: MaterialPatch) -> Self {
        patch.apply(&Material::REGULAR)
    }
}

impl From<Material> for MaterialPatch {
    fn from(m: Material) -> Self {
        MaterialPatch::diff(&Material::REGULAR, &m)
    }
}

/// Writes `m` as a struct expression on the preset constant it differs from
/// least, preferring `prefer` on a tie. `indent` is the indent of the line
/// the expression starts on.
fn rust_material(m: &Material, prefer: Preset, indent: &str, out: &mut String) {
    let mut best = (prefer, MaterialPatch::diff(&prefer.constant().1, m));
    for p in Preset::ALL {
        let patch = MaterialPatch::diff(&p.constant().1, m);
        if patch.len() < best.1.len() {
            best = (p, patch);
        }
    }
    let (preset, patch) = best;
    let name = preset.constant().0;
    if patch.len() == 0 {
        let _ = write!(out, "Material::{name}");
        return;
    }
    out.push_str("Material {\n");
    let inner = format!("{indent}    ");
    patch.rust_fields(&inner, out);
    let _ = write!(out, "{inner}..Material::{name}\n{indent}}}");
}

impl Material {
    /// Returns Rust source for an expression that builds this material:
    /// the preset it differs from least, with the fields that differ.
    ///
    /// ```
    /// # use rust_glass::Material;
    /// let m = Material { blur: 2.0, ..Material::CLEAR };
    /// assert_eq!(m.to_rust(), "Material {\n    blur: 2.0,\n    ..Material::CLEAR\n}");
    /// assert_eq!(Material::THICK.to_rust(), "Material::THICK");
    /// ```
    pub fn to_rust(&self) -> String {
        let mut out = String::new();
        rust_material(self, Preset::Regular, "", &mut out);
        out
    }
}

impl Theme {
    /// Returns Rust source for an expression that builds this theme: the
    /// fields that differ from [`Theme::default`], then `..Theme::default()`.
    ///
    /// ```
    /// # use rust_glass::{Color, Theme};
    /// let theme = Theme { accent: Color::PINK, ..Theme::default() };
    /// assert_eq!(theme.to_rust(), "Theme {\n    accent: Color::hex(0xFF2D6F),\n    ..Theme::default()\n}");
    /// ```
    pub fn to_rust(&self) -> String {
        let mut out = String::new();
        rust_theme(self, "", &mut out);
        out
    }

    /// Returns a Rust file with `pub fn theme() -> Theme`, and with
    /// `pub fn material() -> Material` when `material` is given. Values that
    /// match the defaults are left out. Glass Studio in the showcase writes
    /// its `glass_theme.rs` with this.
    ///
    /// Add the file to a project with `mod glass_theme;` and set the theme
    /// in [`App::setup`](crate::App::setup):
    /// `ctx.theme = glass_theme::theme();`.
    pub fn to_rust_source(&self, material: Option<&Material>) -> String {
        let mut body = String::new();
        if let Some(m) = material {
            body.push_str("\n/// The material.\npub fn material() -> Material {\n    ");
            rust_material(m, Preset::Regular, "    ", &mut body);
            body.push_str("\n}\n");
        }
        body.push_str("\n/// The theme.\npub fn theme() -> Theme {\n    ");
        rust_theme(self, "    ", &mut body);
        body.push_str("\n}\n");

        let names: Vec<_> = [
            "ButtonOrder",
            "Color",
            "Idiom",
            "Material",
            "Platform",
            "RoleOverrides",
            "SurfaceRole",
            "Theme",
        ]
        .into_iter()
        .filter(|n| body.contains(&format!("{n}::")) || body.contains(&format!("-> {n}")))
        .collect();
        let mut out =
            String::from("//! A glass theme for rust-glass, written by `Theme::to_rust_source`.\n\n");
        if names.len() == 1 {
            let _ = write!(out, "use rust_glass::{}", names[0]);
        } else {
            let _ = write!(out, "use rust_glass::{{{}}}", names.join(", "));
        }
        out.push_str(";\n");
        out.push_str(&body);
        out
    }
}

fn rust_theme(theme: &Theme, indent: &str, out: &mut String) {
    let inner = format!("{indent}    ");
    let mut fields = String::new();
    rust_theme_fields(theme, &inner, &mut fields);
    for p in Preset::ALL {
        let m = theme.preset(p);
        if *m != p.constant().1 {
            let _ = write!(fields, "{inner}{}: ", p.name());
            rust_material(m, p, &inner, &mut fields);
            fields.push_str(",\n");
        }
    }
    if !theme.roles.is_empty() {
        let _ = write!(fields, "{inner}roles: RoleOverrides::NONE");
        let deeper = format!("{inner}    ");
        for (role, m) in theme.roles.iter() {
            let _ = write!(fields, "\n{deeper}.with(SurfaceRole::{role:?}, ");
            rust_material(m, role.preset(), &deeper, &mut fields);
            fields.push(')');
        }
        fields.push_str(",\n");
    }
    if fields.is_empty() {
        out.push_str("Theme::default()");
    } else {
        out.push_str("Theme {\n");
        out.push_str(&fields);
        let _ = write!(out, "{inner}..Theme::default()\n{indent}}}");
    }
}

/// Serde for the fields of theme files: floats written as short decimals,
/// integers read as floats, colors as hex strings or arrays.
#[cfg(feature = "serde")]
mod short {
    use serde::de::{self, Deserializer, SeqAccess, Visitor};
    use serde::ser::{SerializeTuple, Serializer};
    use serde::{Deserialize, Serialize};

    use super::Named;
    use crate::color::Color;
    use crate::platform::{ButtonOrder, Idiom, Platform};

    /// A value of a theme file.
    pub(crate) trait Short: Sized {
        fn ser<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error>;
        fn de<'de, D: Deserializer<'de>>(d: D) -> Result<Self, D::Error>;
    }

    pub(crate) fn serialize<T: Short, S: Serializer>(v: &Option<T>, s: S) -> Result<S::Ok, S::Error> {
        match v {
            Some(v) => v.ser(s),
            None => s.serialize_none(),
        }
    }

    pub(crate) fn deserialize<'de, T: Short, D: Deserializer<'de>>(d: D) -> Result<Option<T>, D::Error> {
        T::de(d).map(Some)
    }

    /// The `f64` that prints like the shortest form of `v`, so 0.1 is
    /// written as 0.1 and not as 0.10000000149011612.
    pub(crate) fn wide(v: f32) -> f64 {
        if v.is_finite() { v.to_string().parse().unwrap_or(v as f64) } else { v as f64 }
    }

    /// A float that also reads from an integer.
    pub(crate) struct Num(pub f32);

    impl<'de> Deserialize<'de> for Num {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            struct V;
            impl Visitor<'_> for V {
                type Value = Num;
                fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                    f.write_str("a number")
                }
                fn visit_f64<E: de::Error>(self, v: f64) -> Result<Num, E> {
                    Ok(Num(v as f32))
                }
                fn visit_i64<E: de::Error>(self, v: i64) -> Result<Num, E> {
                    Ok(Num(v as f32))
                }
                fn visit_u64<E: de::Error>(self, v: u64) -> Result<Num, E> {
                    Ok(Num(v as f32))
                }
            }
            d.deserialize_any(V)
        }
    }

    impl Short for f32 {
        fn ser<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            s.serialize_f64(wide(*self))
        }
        fn de<'de, D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            Num::deserialize(d).map(|n| n.0)
        }
    }

    impl Short for bool {
        fn ser<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            s.serialize_bool(*self)
        }
        fn de<'de, D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            bool::deserialize(d)
        }
    }

    impl Short for (f32, f32) {
        fn ser<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            let mut t = s.serialize_tuple(2)?;
            t.serialize_element(&wide(self.0))?;
            t.serialize_element(&wide(self.1))?;
            t.end()
        }
        fn de<'de, D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            let (a, b) = <(Num, Num)>::deserialize(d)?;
            Ok((a.0, b.0))
        }
    }

    impl Short for Color {
        fn ser<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            self.serialize(s)
        }
        fn de<'de, D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            Color::deserialize(d)
        }
    }

    macro_rules! named_short {
        ($($t:ty),*) => {$(
            impl Short for $t {
                fn ser<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                    s.serialize_str(self.file_name())
                }
                fn de<'de, D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                    let name = String::deserialize(d)?;
                    <$t>::from_file_name(&name).ok_or_else(|| {
                        let names: Vec<_> = <$t>::ALL.iter().map(|v| format!("\"{}\"", v.1)).collect();
                        de::Error::custom(format!("unknown value `{name}`, expected one of {}", names.join(", ")))
                    })
                }
            }
        )*};
    }
    named_short!(Platform, Idiom, ButtonOrder);

    /// No tint is written as a color with zero opacity, since TOML has no
    /// null, and such a color reads back as no tint.
    impl Short for Option<Color> {
        fn ser<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            self.unwrap_or(Color::TRANSPARENT).serialize(s)
        }
        fn de<'de, D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            let c = Color::deserialize(d)?;
            Ok((c.a > 0.0).then_some(c))
        }
    }

    /// Colors are hex strings, `"#RRGGBB"` or `"#RRGGBBAA"`, when 8 bits
    /// per component hold them exactly, and `[r, g, b, a]` arrays otherwise.
    impl Serialize for Color {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            if s.is_human_readable() && Color::from_hex_str(&self.to_hex_string()) == Some(*self) {
                return s.serialize_str(&self.to_hex_string());
            }
            let mut t = s.serialize_tuple(4)?;
            for v in self.to_array() {
                t.serialize_element(&wide(v))?;
            }
            t.end()
        }
    }

    impl<'de> Deserialize<'de> for Color {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            struct V;
            impl<'de> Visitor<'de> for V {
                type Value = Color;
                fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                    f.write_str("a color as \"#RRGGBB\", \"#RRGGBBAA\" or [r, g, b, a] from 0 to 1")
                }
                fn visit_str<E: de::Error>(self, v: &str) -> Result<Color, E> {
                    Color::from_hex_str(v)
                        .ok_or_else(|| E::custom(format!("`{v}` is not a color like \"#0A84FF\"")))
                }
                fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Color, A::Error> {
                    let mut c = [1.0f32; 4];
                    let mut n = 0;
                    while let Some(Num(v)) = seq.next_element()? {
                        if n == 4 {
                            return Err(de::Error::invalid_length(5, &self));
                        }
                        c[n] = v;
                        n += 1;
                    }
                    if n < 3 {
                        return Err(de::Error::invalid_length(n, &self));
                    }
                    Ok(Color::rgba(c[0], c[1], c[2], c[3]))
                }
            }
            d.deserialize_any(V)
        }
    }
}

#[cfg(feature = "toml")]
impl Theme {
    /// Reads a theme from TOML. Fields the text leaves out keep their
    /// defaults, and a material table changes only the fields it names.
    /// Needs the `toml` feature.
    ///
    /// ```
    /// # use rust_glass::{Color, Material, SurfaceRole, Theme};
    /// let theme = Theme::from_toml(r##"
    ///     accent = "#FF2D6F"
    ///     glass_tint = 0.2
    ///
    ///     [thick]
    ///     blur = 14
    ///
    ///     [roles.toolbar]
    ///     blur = 3.0
    /// "##)?;
    /// assert_eq!(theme.accent, Color::PINK);
    /// assert_eq!(theme.thick, Material { blur: 14.0, ..Material::THICK });
    /// assert_eq!(theme.material_for(SurfaceRole::Toolbar), Material { blur: 3.0, ..Material::REGULAR });
    /// assert_eq!(theme.body_size, Theme::default().body_size);
    /// # Ok::<(), String>(())
    /// ```
    pub fn from_toml(text: &str) -> Result<Theme, String> {
        toml::from_str(text).map_err(|e| e.to_string())
    }

    /// Writes the theme as TOML, with only the values that differ from
    /// [`Theme::default`]. The default theme is an empty string. Needs the
    /// `toml` feature.
    ///
    /// ```
    /// # use rust_glass::{Color, Theme};
    /// let theme = Theme { accent: Color::PINK, dark: true, ..Theme::default() };
    /// assert_eq!(theme.to_toml(), "dark = true\naccent = \"#FF2D6F\"\n");
    /// assert_eq!(Theme::from_toml(&theme.to_toml()), Ok(theme));
    /// ```
    pub fn to_toml(&self) -> String {
        toml::to_string(self).unwrap_or_else(|e| panic!("a theme always converts to TOML: {e}"))
    }

    /// Reads a theme from a TOML file. See [`Theme::from_toml`]. Needs the
    /// `toml` feature.
    pub fn load(path: impl AsRef<std::path::Path>) -> Result<Theme, String> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Theme::from_toml(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Writes the theme to a TOML file. See [`Theme::to_toml`]. Needs the
    /// `toml` feature.
    pub fn save(&self, path: impl AsRef<std::path::Path>) -> Result<(), String> {
        let path = path.as_ref();
        std::fs::write(path, self.to_toml()).map_err(|e| format!("{}: {e}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::RoleOverrides;

    /// A theme that sets a bit of everything.
    pub(crate) fn sample() -> Theme {
        Theme {
            dark: true,
            accent: Color::rgba(0.9, 0.3, 0.123, 0.8),
            glass_tint: 0.1,
            control_height: 40.0,
            regular: Material { blur: 3.5, light_range: (0.5, 0.97), ..Material::REGULAR },
            clear: Material { tint: Some(Color::TEAL.alpha(0.4)), ..Material::CLEAR },
            lens: Material { tint: None, ..Material::BLOB },
            roles: RoleOverrides::NONE
                .with(SurfaceRole::Toolbar, Material { blur: 3.0, rim: 0.9, ..Material::REGULAR })
                .with(SurfaceRole::Sheet, Material::THICK)
                .with(SurfaceRole::Lens, Material { tint: Some(Color::hex(0x123456)), ..Material::LENS }),
            ..Theme::default()
        }
    }

    #[test]
    fn patch_round_trip() {
        let m = Material { blur: 1.0, tint: Some(Color::RED), ..Material::CLEAR };
        let patch = MaterialPatch::diff(&Material::CLEAR, &m);
        assert_eq!(patch.len(), 2);
        assert_eq!(patch.apply(&Material::CLEAR), m);
    }

    #[test]
    fn rust_of_default_theme() {
        assert_eq!(Theme::default().to_rust(), "Theme::default()");
        let src = Theme::default().to_rust_source(None);
        assert!(src.contains("use rust_glass::Theme;"), "{src}");
    }

    #[test]
    fn rust_names_roles() {
        let src = sample().to_rust_source(Some(&Material::CLEAR));
        assert!(src.contains(".with(SurfaceRole::Toolbar, Material {"), "{src}");
        assert!(src.contains("accent: Color::rgba(0.9, 0.3, 0.123, 0.8),"), "{src}");
        assert!(src.contains("pub fn material() -> Material {\n    Material::CLEAR\n}"), "{src}");
    }

    #[cfg(feature = "toml")]
    mod toml_files {
        use super::*;

        #[test]
        fn default_is_empty() {
            assert_eq!(Theme::default().to_toml(), "");
            assert_eq!(Theme::from_toml(""), Ok(Theme::default()));
        }

        #[test]
        fn round_trip() {
            let theme = sample();
            let text = theme.to_toml();
            assert_eq!(Theme::from_toml(&text), Ok(theme), "{text}");
            // Short decimals, not the digits of the f32 widened to f64.
            assert!(text.contains("glass_tint = 0.1\n"), "{text}");
            assert!(text.contains("light_range = [0.5, 0.97]"), "{text}");
            // Exact 8 bit colors as hex, others as arrays.
            assert!(text.contains("tint = \"#30B0C766\""), "{text}");
            assert!(text.contains("accent = [0.9, 0.3, 0.123, 0.8]"), "{text}");
            // A role that matches its preset is kept, as an empty table.
            assert!(text.contains("[roles.sheet]"), "{text}");
        }

        #[test]
        fn platform_settings() {
            let mut theme = Theme { long_press: 0.8, idiom: Idiom::Touch, ..Theme::default() };
            theme.set_platform(if Platform::current() == Platform::Windows {
                Platform::MacOs
            } else {
                Platform::Windows
            });
            let text = theme.to_toml();
            assert!(text.contains("idiom = \"touch\"\n"), "{text}");
            assert!(text.contains("long_press = 0.8\n"), "{text}");
            assert!(text.contains("button_order = \"primary_"), "{text}");
            assert_eq!(Theme::from_toml(&text), Ok(theme.clone()), "{text}");
            let err = Theme::from_toml("idiom = \"watch\"").unwrap_err();
            assert!(err.contains("\"desktop\", \"touch\""), "{err}");
            let src = theme.to_rust();
            assert!(src.contains("idiom: Idiom::Touch,"), "{src}");
        }

        #[test]
        fn partial_files_start_from_defaults() {
            let theme = Theme::from_toml("[clear]\nblur = 1\n\n[roles.menu]\nrim = 0.5\n").unwrap();
            assert_eq!(theme.clear, Material { blur: 1.0, ..Material::CLEAR });
            assert_eq!(theme.material_for(SurfaceRole::Menu), Material { rim: 0.5, ..Material::THICK });
            assert_eq!(theme.material_for(SurfaceRole::Sheet), Material::THICK);
            // A role starts from its preset as the file changes it.
            let theme = Theme::from_toml("[thick]\nblur = 20.0\n[roles.sheet]\nrim = 0.1\n").unwrap();
            let sheet = theme.material_for(SurfaceRole::Sheet);
            assert_eq!((sheet.blur, sheet.rim), (20.0, 0.1));
        }

        #[test]
        fn colors() {
            let theme = Theme::from_toml("accent = \"#0A84FFCC\"\n[regular]\ntint = [1, 0, 0]\n").unwrap();
            assert_eq!(theme.accent, Color::BLUE.alpha(0xCC as f32 / 255.0));
            assert_eq!(theme.regular.tint, Some(Color::rgb(1.0, 0.0, 0.0)));
            let theme = Theme::from_toml("[clear]\ntint = \"#00000000\"\n").unwrap();
            assert_eq!(theme.clear.tint, None);
            let lens = Theme { lens: Material { tint: None, ..Material::BLOB }, ..Theme::default() };
            assert_eq!(Theme::from_toml(&lens.to_toml()), Ok(lens));
        }

        #[test]
        fn errors_name_the_problem() {
            let e = Theme::from_toml("blurr = 1.0").unwrap_err();
            assert!(e.contains("blurr"), "{e}");
            let e = Theme::from_toml("[roles.toolbr]\nblur = 1.0").unwrap_err();
            assert!(e.contains("toolbr") && e.contains("toolbar"), "{e}");
            let e = Theme::from_toml("accent = \"blue\"").unwrap_err();
            assert!(e.contains("blue"), "{e}");
        }

        #[test]
        fn material_alone() {
            let m = Material { blur: 2.0, ..Material::REGULAR };
            let text = toml::to_string(&m).unwrap();
            assert_eq!(text, "blur = 2.0\n");
            assert_eq!(toml::from_str::<Material>(&text).unwrap(), m);
        }

        #[test]
        fn save_and_load() {
            let path = std::env::temp_dir().join(format!("rust-glass-theme-{}.toml", std::process::id()));
            sample().save(&path).unwrap();
            assert_eq!(Theme::load(&path), Ok(sample()));
            std::fs::remove_file(&path).unwrap();
            assert!(Theme::load(&path).unwrap_err().contains("rust-glass-theme"));
        }
    }
}
