//! Appearance and accessibility settings shared by every widget.

use crate::color::Color;
use crate::material::Material;
use crate::platform::{ButtonOrder, Idiom, Platform};
use crate::text::{TextStyle, Weight};

/// Appearance and accessibility settings. Change them through
/// [`Context::theme`](crate::Context::theme) at any time.
///
/// Widgets ask for their glass with [`Theme::material_for`] and a
/// [`SurfaceRole`]. A role uses one of the preset fields below, unless
/// [`Theme::roles`] sets a material of its own.
///
/// With the `serde` feature a theme serializes as the fields that differ
/// from [`Theme::default`], and a partial file starts from the defaults. The
/// `toml` feature adds `Theme::from_toml`, `Theme::to_toml`, `Theme::load`
/// and `Theme::save`.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(try_from = "crate::theme_io::ThemeFile", into = "crate::theme_io::ThemeFile")
)]
pub struct Theme {
    /// Dark appearance for content. Small glass elements still switch between
    /// light and dark on their own, depending on what is behind them.
    pub dark: bool,
    /// Color of prominent buttons, selections and focus rings.
    pub accent: Color,
    /// How tinted glass is, from 0 (clearest) to 1 (fully tinted). This is
    /// the system wide transparency setting of iOS 27. The material presets
    /// are tuned for [`Theme::DEFAULT_GLASS_TINT`].
    pub glass_tint: f32,
    /// Lets small glass elements switch between light and dark with what is
    /// behind them.
    pub adaptive: bool,
    /// Makes glass nearly opaque.
    pub reduce_transparency: bool,
    /// Replaces bouncy springs with short, calm ones and turns off stretching.
    pub reduce_motion: bool,
    /// Strengthens outlines and edges.
    pub increase_contrast: bool,

    /// The platform whose conventions widgets follow.
    /// [`Theme::set_platform`] also fills in the settings that depend on it.
    pub platform: Platform,
    /// The kind of input the app is made for.
    pub idiom: Idiom,
    /// Where the primary button of an alert goes.
    pub button_order: ButtonOrder,
    /// How long a press is held before it opens a context menu, in seconds.
    pub long_press: f32,

    /// Material of controls and bars.
    pub regular: Material,
    /// Material of clear buttons over media.
    pub clear: Material,
    /// Material of menus, sheets, windows and panels.
    pub thick: Material,
    /// Material of a lifted slider, switch or segment thumb.
    pub lens: Material,
    /// Material of the lifted tab bar selection.
    pub blob: Material,
    /// Material that bends the tab labels under the lifted selection.
    pub blob_labels: Material,

    /// Height of buttons and fields, in points.
    pub control_height: f32,
    /// Default gap between widgets, in points.
    pub spacing: f32,
    /// Font size of body text.
    pub body_size: f32,
    /// Font size of captions.
    pub caption_size: f32,
    /// Font size of headings.
    pub title_size: f32,
    /// Fonts of large titles and bars.
    pub typography: Typography,
    /// Materials for single roles, in place of the preset fields above.
    pub roles: RoleOverrides,
}

/// Fonts of large titles and bars. Sizes and places follow iOS 27; the
/// weights are yours to choose. The defaults were measured on an iPhone with
/// Bold Text turned on, so they are about one step heavier than iOS without
/// it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Typography {
    /// The [`LargeTitle`](crate::prelude::LargeTitle).
    pub large_title: TextStyle,
    /// The line below a large title.
    pub large_subtitle: TextStyle,
    /// The title in a navigation bar.
    pub bar_title: TextStyle,
    /// The line below the title in a navigation bar.
    pub bar_subtitle: TextStyle,
    /// Text on bar buttons.
    pub bar_label: TextStyle,
    /// The hint in a search field on a bar.
    pub search_hint: TextStyle,
}

impl Typography {
    /// The weights measured on iOS 27 with Bold Text on.
    pub const DEFAULT: Typography = Typography {
        large_title: TextStyle::new(34.0).weight(Weight::Heavy),
        large_subtitle: TextStyle::new(15.0),
        bar_title: TextStyle::new(17.0).weight(Weight::Bold),
        bar_subtitle: TextStyle::new(12.0),
        bar_label: TextStyle::new(17.0).weight(Weight::Semibold),
        search_hint: TextStyle::new(17.0).weight(Weight::Medium),
    };
}

impl Default for Typography {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            dark: false,
            accent: Color::BLUE,
            glass_tint: Theme::DEFAULT_GLASS_TINT,
            adaptive: true,
            reduce_transparency: false,
            reduce_motion: false,
            increase_contrast: false,
            platform: Platform::current(),
            idiom: Idiom::current(),
            button_order: Platform::current().button_order(),
            long_press: Theme::DEFAULT_LONG_PRESS,
            regular: Material::REGULAR,
            clear: Material::CLEAR,
            thick: Material::THICK,
            lens: Material::LENS,
            blob: Material::BLOB,
            blob_labels: Material::BLOB_LABELS,
            control_height: 36.0,
            spacing: 10.0,
            body_size: 14.0,
            caption_size: 12.0,
            title_size: 24.0,
            typography: Typography::DEFAULT,
            roles: RoleOverrides::NONE,
        }
    }
}

impl Theme {
    /// The default of [`Theme::glass_tint`], between clear and tinted.
    pub const DEFAULT_GLASS_TINT: f32 = 0.35;
    /// The default of [`Theme::long_press`]: the 0.5 seconds of
    /// `UILongPressGestureRecognizer`, also used by Flutter.
    pub const DEFAULT_LONG_PRESS: f32 = 0.5;

    /// Switches to the conventions of `platform`, including its
    /// [`Theme::button_order`].
    pub fn set_platform(&mut self, platform: Platform) {
        self.platform = platform;
        self.button_order = platform.button_order();
    }

    /// Returns the material of glass that plays `role`: the override in
    /// [`Theme::roles`] if there is one, or else the preset field the role
    /// uses (see [`Theme::preset_for`]).
    ///
    /// ```
    /// # use rust_glass::{Material, SurfaceRole, Theme};
    /// let mut theme = Theme::default();
    /// assert_eq!(theme.material_for(SurfaceRole::Toolbar), theme.regular);
    /// theme.roles.set(SurfaceRole::Toolbar, Material { blur: 3.0, ..Material::REGULAR });
    /// assert_eq!(theme.material_for(SurfaceRole::Toolbar).blur, 3.0);
    /// assert_eq!(theme.material_for(SurfaceRole::Control), theme.regular);
    /// ```
    pub fn material_for(&self, role: SurfaceRole) -> Material {
        match self.roles.get(role) {
            Some(m) => *m,
            None => self.preset_for(role),
        }
    }

    /// Returns the preset field a role uses when [`Theme::roles`] has no
    /// material for it: [`Theme::regular`] for controls and bars,
    /// [`Theme::clear`] over media, [`Theme::thick`] for panels, menus and
    /// sheets, and the lens and blob fields for lifted thumbs and the tab
    /// bar selection.
    pub fn preset_for(&self, role: SurfaceRole) -> Material {
        *self.preset(role.preset())
    }

    pub(crate) fn preset(&self, preset: Preset) -> &Material {
        match preset {
            Preset::Regular => &self.regular,
            Preset::Clear => &self.clear,
            Preset::Thick => &self.thick,
            Preset::Lens => &self.lens,
            Preset::Blob => &self.blob,
            Preset::BlobLabels => &self.blob_labels,
        }
    }

    /// How far the tint setting is past the default, from 0 to 1.
    pub(crate) fn tint_above_default(&self) -> f32 {
        if self.reduce_transparency {
            1.0
        } else {
            ((self.glass_tint - Self::DEFAULT_GLASS_TINT) / (1.0 - Self::DEFAULT_GLASS_TINT)).clamp(0.0, 1.0)
        }
    }

    /// How milky the lifted tab bar selection is, from 0 to 1.
    pub(crate) fn tab_blob_veil(&self) -> f32 {
        if self.reduce_transparency { 1.0 } else { self.glass_tint.clamp(0.0, 1.0) * 0.75 }
    }
    /// Returns the color of text on the window background.
    pub fn text_color(&self) -> Color {
        if self.dark { Color::gray(0.97) } else { Color::gray(0.04) }
    }
    /// Returns the window background color.
    pub fn background_color(&self) -> Color {
        if self.dark { Color::gray(0.07) } else { Color::gray(0.95) }
    }
}

/// The part a piece of glass plays in the interface. Widgets ask the theme
/// for the material of their role with [`Theme::material_for`], so a theme
/// can tune toolbars apart from buttons, or sheets apart from menus.
///
/// Every role starts from one of the preset fields of [`Theme`]. In a theme
/// file a role is written in snake case, as [`SurfaceRole::name`] returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SurfaceRole {
    /// Buttons, fields, menu buttons, steppers, checkboxes and color wells.
    /// Uses [`Theme::regular`].
    Control,
    /// Clear buttons over photos and video. Uses [`Theme::clear`].
    ControlOverMedia,
    /// Bars along an edge of the window, such as the tab bar. Uses
    /// [`Theme::regular`].
    Bar,
    /// Buttons on bars and groups of buttons on one piece of glass: the
    /// items of a navigation bar and a toolbar, button groups and split
    /// buttons. Uses [`Theme::regular`].
    Toolbar,
    /// A sidebar beside the content. Uses [`Theme::thick`].
    Sidebar,
    /// Panels at a fixed place, the default of
    /// [`Panel`](crate::widgets::panel::Panel). Uses [`Theme::thick`].
    Panel,
    /// Glass cards that group content in a page. Uses [`Theme::thick`].
    Card,
    /// Menus, combo box lists and other popups that grow out of their
    /// control. Uses [`Theme::thick`].
    Menu,
    /// Tooltips. Uses [`Theme::thick`].
    Tooltip,
    /// Sheets that slide up from the bottom. Uses [`Theme::thick`].
    Sheet,
    /// Alerts and modal dialogs over a dimmed window. Uses [`Theme::thick`].
    Dialog,
    /// Windows inside the window. Uses [`Theme::thick`].
    Window,
    /// Toasts. Uses [`Theme::thick`].
    Toast,
    /// The plate of glass under a dragged item. Uses [`Theme::regular`].
    Lifted,
    /// The lens a slider, switch or segment thumb turns into while it is
    /// held, and the loupe of the color picker. Uses [`Theme::lens`].
    Lens,
    /// The lifted selection of a tab bar. Uses [`Theme::blob`].
    Selection,
    /// The glass that bends the labels under the lifted selection. Uses
    /// [`Theme::blob_labels`].
    SelectionLabels,
}

/// A preset field of [`Theme`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Preset {
    Regular,
    Clear,
    Thick,
    Lens,
    Blob,
    BlobLabels,
}

impl Preset {
    pub(crate) const ALL: [Preset; 6] =
        [Preset::Regular, Preset::Clear, Preset::Thick, Preset::Lens, Preset::Blob, Preset::BlobLabels];

    pub(crate) const fn name(self) -> &'static str {
        match self {
            Preset::Regular => "regular",
            Preset::Clear => "clear",
            Preset::Thick => "thick",
            Preset::Lens => "lens",
            Preset::Blob => "blob",
            Preset::BlobLabels => "blob_labels",
        }
    }

    /// The constant on [`Material`] the default theme uses.
    pub(crate) const fn constant(self) -> (&'static str, Material) {
        match self {
            Preset::Regular => ("REGULAR", Material::REGULAR),
            Preset::Clear => ("CLEAR", Material::CLEAR),
            Preset::Thick => ("THICK", Material::THICK),
            Preset::Lens => ("LENS", Material::LENS),
            Preset::Blob => ("BLOB", Material::BLOB),
            Preset::BlobLabels => ("BLOB_LABELS", Material::BLOB_LABELS),
        }
    }
}

impl SurfaceRole {
    /// The number of roles.
    pub const COUNT: usize = 17;

    /// Every role, in the order of the declaration.
    pub const ALL: [SurfaceRole; SurfaceRole::COUNT] = [
        SurfaceRole::Control,
        SurfaceRole::ControlOverMedia,
        SurfaceRole::Bar,
        SurfaceRole::Toolbar,
        SurfaceRole::Sidebar,
        SurfaceRole::Panel,
        SurfaceRole::Card,
        SurfaceRole::Menu,
        SurfaceRole::Tooltip,
        SurfaceRole::Sheet,
        SurfaceRole::Dialog,
        SurfaceRole::Window,
        SurfaceRole::Toast,
        SurfaceRole::Lifted,
        SurfaceRole::Lens,
        SurfaceRole::Selection,
        SurfaceRole::SelectionLabels,
    ];

    /// Returns the name of the role in snake case, as theme files write it.
    pub const fn name(self) -> &'static str {
        match self {
            SurfaceRole::Control => "control",
            SurfaceRole::ControlOverMedia => "control_over_media",
            SurfaceRole::Bar => "bar",
            SurfaceRole::Toolbar => "toolbar",
            SurfaceRole::Sidebar => "sidebar",
            SurfaceRole::Panel => "panel",
            SurfaceRole::Card => "card",
            SurfaceRole::Menu => "menu",
            SurfaceRole::Tooltip => "tooltip",
            SurfaceRole::Sheet => "sheet",
            SurfaceRole::Dialog => "dialog",
            SurfaceRole::Window => "window",
            SurfaceRole::Toast => "toast",
            SurfaceRole::Lifted => "lifted",
            SurfaceRole::Lens => "lens",
            SurfaceRole::Selection => "selection",
            SurfaceRole::SelectionLabels => "selection_labels",
        }
    }

    /// Returns the role with this [`name`](SurfaceRole::name).
    pub fn from_name(name: &str) -> Option<SurfaceRole> {
        SurfaceRole::ALL.into_iter().find(|r| r.name() == name)
    }

    /// Returns the name of the preset field of [`Theme`] the role starts
    /// from, such as `"regular"`.
    pub const fn preset_name(self) -> &'static str {
        self.preset().name()
    }

    pub(crate) const fn preset(self) -> Preset {
        match self {
            SurfaceRole::Control | SurfaceRole::Bar | SurfaceRole::Toolbar | SurfaceRole::Lifted => {
                Preset::Regular
            }
            SurfaceRole::ControlOverMedia => Preset::Clear,
            SurfaceRole::Sidebar
            | SurfaceRole::Panel
            | SurfaceRole::Card
            | SurfaceRole::Menu
            | SurfaceRole::Tooltip
            | SurfaceRole::Sheet
            | SurfaceRole::Dialog
            | SurfaceRole::Window
            | SurfaceRole::Toast => Preset::Thick,
            SurfaceRole::Lens => Preset::Lens,
            SurfaceRole::Selection => Preset::Blob,
            SurfaceRole::SelectionLabels => Preset::BlobLabels,
        }
    }
}

/// Materials for single [`SurfaceRole`]s, in place of the preset fields of
/// [`Theme`]. Empty by default. It is a fixed table, so reading it never
/// allocates.
///
/// ```
/// # use rust_glass::{Material, RoleOverrides, SurfaceRole};
/// const ROLES: RoleOverrides = RoleOverrides::NONE
///     .with(SurfaceRole::Toolbar, Material { blur: 3.0, ..Material::REGULAR });
/// assert_eq!(ROLES.get(SurfaceRole::Toolbar).map(|m| m.blur), Some(3.0));
/// assert!(ROLES.get(SurfaceRole::Control).is_none());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoleOverrides {
    materials: [Option<Material>; SurfaceRole::COUNT],
}

impl Default for RoleOverrides {
    fn default() -> Self {
        RoleOverrides::NONE
    }
}

impl RoleOverrides {
    /// No overrides: every role uses its preset field.
    pub const NONE: RoleOverrides = RoleOverrides { materials: [None; SurfaceRole::COUNT] };

    /// Returns the table with `material` set for `role`.
    pub const fn with(mut self, role: SurfaceRole, material: Material) -> Self {
        self.materials[role as usize] = Some(material);
        self
    }
    /// Returns the material set for `role`, if any.
    pub fn get(&self, role: SurfaceRole) -> Option<&Material> {
        self.materials[role as usize].as_ref()
    }
    /// Returns the material set for `role` to change it in place, if any.
    pub fn get_mut(&mut self, role: SurfaceRole) -> Option<&mut Material> {
        self.materials[role as usize].as_mut()
    }
    /// Sets the material of `role`.
    pub fn set(&mut self, role: SurfaceRole, material: Material) {
        self.materials[role as usize] = Some(material);
    }
    /// Removes the material of `role`, so it uses its preset field again, and
    /// returns what was set.
    pub fn remove(&mut self, role: SurfaceRole) -> Option<Material> {
        self.materials[role as usize].take()
    }
    /// Returns `true` when no role has a material of its own.
    pub fn is_empty(&self) -> bool {
        self.materials.iter().all(Option::is_none)
    }
    /// Returns the roles that have a material of their own, in the order of
    /// [`SurfaceRole::ALL`].
    pub fn iter(&self) -> impl Iterator<Item = (SurfaceRole, &Material)> {
        SurfaceRole::ALL.into_iter().filter_map(|r| self.get(r).map(|m| (r, m)))
    }
}

/// What a widget is drawn on. It decides the colors of labels and fills.
///
/// Read it from [`Ui::surface`](crate::Ui::surface) when you draw your own
/// widget, so it looks right on content and on glass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Surface {
    /// Directly on app content.
    Content {
        /// The content has the dark appearance.
        dark: bool,
    },
    /// On a glass element.
    Glass {
        /// How dark the glass is, from 0 (light) to 1 (dark).
        dark: f32,
    },
}

impl Surface {
    /// Returns how dark the surface is, from 0 (light) to 1 (dark).
    pub fn darkness(&self) -> f32 {
        match self {
            Surface::Content { dark } => *dark as u32 as f32,
            Surface::Glass { dark } => *dark,
        }
    }
    /// Returns `true` on glass.
    pub fn is_glass(&self) -> bool {
        matches!(self, Surface::Glass { .. })
    }
    /// Returns the color of primary text.
    pub fn text_color(&self) -> Color {
        Color::gray(0.04).lerp(Color::gray(0.99), self.darkness())
    }
    /// Returns the color of less important text.
    pub fn secondary_color(&self) -> Color {
        Color::black(0.52).lerp(Color::white(0.62), self.darkness())
    }
    /// Returns the color of hints and disabled text.
    pub fn tertiary_color(&self) -> Color {
        Color::black(0.30).lerp(Color::white(0.36), self.darkness())
    }
    /// Returns the fill of tracks, wells and hovered rows.
    pub fn fill_color(&self) -> Color {
        Color::black(0.085).lerp(Color::white(0.13), self.darkness())
    }
    /// Returns a stronger fill, for selections and switches that are off.
    pub fn strong_fill_color(&self) -> Color {
        Color::black(0.15).lerp(Color::white(0.22), self.darkness())
    }
    /// Returns the color of separator lines.
    pub fn separator_color(&self) -> Color {
        Color::black(0.10).lerp(Color::white(0.14), self.darkness())
    }
    /// Returns the color of a thumb at rest.
    pub fn thumb_color(&self) -> Color {
        Color::WHITE.lerp(Color::gray(0.96), self.darkness())
    }
}
