//! Official `compose-miuix-ui/miuix` (`miuix-icons-symbol`, Apache-2.0)
//! variable symbol icon component and `Icons` registry (920 glyphs, continuous
//! variable weight `wght = 150..700`).

use std::{cell::RefCell, collections::HashMap};

use nsh_core::{
    canvas::Drawing,
    element::{CanvasView, JsHost, JsIn, JsOwned, PropError, TsTypes, canvas, module},
    prelude::*,
};

thread_local! {
    static DRAWING_CACHE: RefCell<HashMap<(usize, u16), Drawing>> = RefCell::new(HashMap::with_capacity(1024));
}

pub(crate) fn cached_symbol_drawing(name: &str, wght: f32) -> Drawing {
    let idx = find_symbol_index(name);
    // Exact integer quantization preserves official `WEIGHT_NORMAL = 305` and every `step=1` tick.
    let q = wght.clamp(150.0, 700.0).round() as u16;
    DRAWING_CACHE.with(|cache| {
        let mut map = cache.borrow_mut();
        if let Some(d) = map.get(&(idx, q)) {
            return d.clone();
        }
        let d = render_symbol_drawing(idx, q as f32);
        if map.len() > 4096 {
            // Retain official symbol weight presets (`150/250/305/330/430/500/700`) and evict
            // intermediate continuous-drag buckets instead of nuking the whole cache at once.
            map.retain(|&(_, w), _| matches!(w, 150 | 250 | 305 | 330 | 430 | 500 | 700));
            if map.len() > 4096 {
                map.retain(|&(_, w), _| w == 330);
            }
        }
        map.insert((idx, q), d.clone());
        d
    })
}

use super::{
    motion,
    size::Size,
    symbol::{
        WEIGHT_DEMIBOLD, WEIGHT_LIGHT, WEIGHT_MAX, WEIGHT_MEDIUM, WEIGHT_NORMAL, WEIGHT_REGULAR,
        find_symbol_index, render_symbol_drawing, render_symbol_svg,
    },
    symbol_data::SYMBOLS,
};
use crate::theme::{
    Theme, Token, kind,
    semantic::{ICON_SIZE_LG, ICON_SIZE_MD, ICON_SIZE_SM, ICON_SIZE_XS, ON_SURFACE},
    theme,
};

/// Variable weight preset for [`Icon`], mapped 1:1 to Miuix `SymbolWeights`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum IconWeight {
    /// Light (`wght = 250`).
    Light,
    /// Normal (`wght = 305`).
    Normal,
    /// Regular (`wght = 330`, Miuix default).
    #[default]
    Regular,
    /// Medium (`wght = 430`).
    Medium,
    /// Semibold / Demibold (`wght = 500`).
    Semibold,
    /// Bold (`wght = 700`).
    Bold,
}

nsh_core::static_reactive!(IconWeight: IconWeight);

impl IconWeight {
    /// Numeric variable `wght` axis value (`150.0..=700.0`).
    pub const fn wght(self) -> f32 {
        match self {
            Self::Light => WEIGHT_LIGHT,
            Self::Normal => WEIGHT_NORMAL,
            Self::Regular => WEIGHT_REGULAR,
            Self::Medium => WEIGHT_MEDIUM,
            Self::Semibold => WEIGHT_DEMIBOLD,
            Self::Bold => WEIGHT_MAX,
        }
    }
}

/// Official `miuix-icons-symbol` icon name (accepts all 920 PascalCase symbol
/// names such as `"HomeScreen"`, `"Tune"`, `"Close1"`, `"Next"`, as well as
/// backwards-compatible aliases).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IconName(SharedString);

nsh_core::static_reactive!(IconName: IconName);

impl Default for IconName {
    fn default() -> Self {
        Self::Add
    }
}

impl IconName {
    /// Creates an [`IconName`] from a static string without allocating.
    pub const fn new_static(name: &'static str) -> Self {
        Self(SharedString::new_static(name))
    }

    /// Underlying symbol name string.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// Renders this icon to an inline SVG at the given continuous `wght` (`150..=700`).
    pub fn svg_markup(&self, wght: f32) -> String {
        let idx = find_symbol_index(self.as_str());
        render_symbol_svg(idx, wght)
    }

    // ---- Official Miuix Symbol Constants ----
    /// Official `Add` symbol.
    #[allow(non_upper_case_globals)]
    pub const Add: Self = Self::new_static("Add");
    /// Official `AppSettings` symbol.
    #[allow(non_upper_case_globals)]
    pub const AppSettings: Self = Self::new_static("AppSettings");
    /// Official `Back` symbol.
    #[allow(non_upper_case_globals)]
    pub const Back: Self = Self::new_static("Back");
    /// Official `Book` symbol.
    #[allow(non_upper_case_globals)]
    pub const Book: Self = Self::new_static("Book");
    /// Official `CallOutMenu` symbol.
    #[allow(non_upper_case_globals)]
    pub const CallOutMenu: Self = Self::new_static("CallOutMenu");
    /// Official `ChevronBackward` symbol.
    #[allow(non_upper_case_globals)]
    pub const ChevronBackward: Self = Self::new_static("ChevronBackward");
    /// Official `ChevronForward` symbol.
    #[allow(non_upper_case_globals)]
    pub const ChevronForward: Self = Self::new_static("ChevronForward");
    /// Official `Close1` symbol.
    #[allow(non_upper_case_globals)]
    pub const Close1: Self = Self::new_static("Close1");
    /// Official `Contacts` symbol.
    #[allow(non_upper_case_globals)]
    pub const Contacts: Self = Self::new_static("Contacts");
    /// Official `ContactsCircle` symbol.
    #[allow(non_upper_case_globals)]
    pub const ContactsCircle: Self = Self::new_static("ContactsCircle");
    /// Official `Copy` symbol.
    #[allow(non_upper_case_globals)]
    pub const Copy: Self = Self::new_static("Copy");
    /// Official `Custom` symbol.
    #[allow(non_upper_case_globals)]
    pub const Custom: Self = Self::new_static("Custom");
    /// Official `DecorationMaintenance` symbol.
    #[allow(non_upper_case_globals)]
    pub const DecorationMaintenance: Self = Self::new_static("DecorationMaintenance");
    /// Official `Delete` symbol.
    #[allow(non_upper_case_globals)]
    pub const Delete: Self = Self::new_static("Delete");
    /// Official `Desktop` symbol.
    #[allow(non_upper_case_globals)]
    pub const Desktop: Self = Self::new_static("Desktop");
    /// Official `DisplayBrightness` symbol.
    #[allow(non_upper_case_globals)]
    pub const DisplayBrightness: Self = Self::new_static("DisplayBrightness");
    /// Official `Edit` symbol.
    #[allow(non_upper_case_globals)]
    pub const Edit: Self = Self::new_static("Edit");
    /// Official `Email` symbol.
    #[allow(non_upper_case_globals)]
    pub const Email: Self = Self::new_static("Email");
    /// Official `Favorites` symbol.
    #[allow(non_upper_case_globals)]
    pub const Favorites: Self = Self::new_static("Favorites");
    /// Official `HomeScreen` symbol.
    #[allow(non_upper_case_globals)]
    pub const HomeScreen: Self = Self::new_static("HomeScreen");
    /// Official `Image` symbol.
    #[allow(non_upper_case_globals)]
    pub const Image: Self = Self::new_static("Image");
    /// Official `Info` symbol.
    #[allow(non_upper_case_globals)]
    pub const Info: Self = Self::new_static("Info");
    /// Official `Link` symbol.
    #[allow(non_upper_case_globals)]
    pub const Link: Self = Self::new_static("Link");
    /// Official `Messages` symbol.
    #[allow(non_upper_case_globals)]
    pub const Messages: Self = Self::new_static("Messages");
    /// Official `More` symbol.
    #[allow(non_upper_case_globals)]
    pub const More: Self = Self::new_static("More");
    /// Official `Next` symbol.
    #[allow(non_upper_case_globals)]
    pub const Next: Self = Self::new_static("Next");
    /// Official `Ok` symbol.
    #[allow(non_upper_case_globals)]
    pub const Ok: Self = Self::new_static("Ok");
    /// Official `PageDown` symbol.
    #[allow(non_upper_case_globals)]
    pub const PageDown: Self = Self::new_static("PageDown");
    /// Official `PageUp` symbol.
    #[allow(non_upper_case_globals)]
    pub const PageUp: Self = Self::new_static("PageUp");
    /// Official `Photos` symbol.
    #[allow(non_upper_case_globals)]
    pub const Photos: Self = Self::new_static("Photos");
    /// Official `Refresh` symbol.
    #[allow(non_upper_case_globals)]
    pub const Refresh: Self = Self::new_static("Refresh");
    /// Official `Remove1` symbol.
    #[allow(non_upper_case_globals)]
    pub const Remove1: Self = Self::new_static("Remove1");
    /// Official `Search` symbol.
    #[allow(non_upper_case_globals)]
    pub const Search: Self = Self::new_static("Search");
    /// Official `SearchBoxClear` symbol.
    #[allow(non_upper_case_globals)]
    pub const SearchBoxClear: Self = Self::new_static("SearchBoxClear");
    /// Official `Settings` symbol.
    #[allow(non_upper_case_globals)]
    pub const Settings: Self = Self::new_static("Settings");
    /// Official `Sidebar` symbol.
    #[allow(non_upper_case_globals)]
    pub const Sidebar: Self = Self::new_static("Sidebar");
    /// Official `SidebarCollapse` symbol.
    #[allow(non_upper_case_globals)]
    pub const SidebarCollapse: Self = Self::new_static("SidebarCollapse");
    /// Official `SidebarExpand` symbol.
    #[allow(non_upper_case_globals)]
    pub const SidebarExpand: Self = Self::new_static("SidebarExpand");
    /// Official `Theme` symbol.
    #[allow(non_upper_case_globals)]
    pub const Theme: Self = Self::new_static("Theme");
    /// Official `TimeLapse` symbol.
    #[allow(non_upper_case_globals)]
    pub const TimeLapse: Self = Self::new_static("TimeLapse");
    /// Official `Tune` symbol.
    #[allow(non_upper_case_globals)]
    pub const Tune: Self = Self::new_static("Tune");
    /// Official `Wallpaper` symbol.
    #[allow(non_upper_case_globals)]
    pub const Wallpaper: Self = Self::new_static("Wallpaper");
    /// Official `Widget` symbol.
    #[allow(non_upper_case_globals)]
    pub const Widget: Self = Self::new_static("Widget");

    // ---- Semantic Aliases Mapped to Official Miuix Symbols ----
    /// Alias mapped to official `TimeLapse`.
    #[allow(non_upper_case_globals)]
    pub const Activity: Self = Self::TimeLapse;
    /// Alias mapped to official `Ok`.
    #[allow(non_upper_case_globals)]
    pub const Check: Self = Self::Ok;
    /// Alias mapped to official `PageDown`.
    #[allow(non_upper_case_globals)]
    pub const ChevronDown: Self = Self::PageDown;
    /// Alias mapped to official `ChevronBackward`.
    #[allow(non_upper_case_globals)]
    pub const ChevronLeft: Self = Self::ChevronBackward;
    /// Alias mapped to official `Next`.
    #[allow(non_upper_case_globals)]
    pub const ChevronRight: Self = Self::Next;
    /// Alias mapped to official `PageUp`.
    #[allow(non_upper_case_globals)]
    pub const ChevronUp: Self = Self::PageUp;
    /// Alias mapped to official `CallOutMenu`.
    #[allow(non_upper_case_globals)]
    pub const ChevronsUpDown: Self = Self::CallOutMenu;
    /// Alias mapped to official `HomeScreen`.
    #[allow(non_upper_case_globals)]
    pub const Home: Self = Self::HomeScreen;
    /// Alias mapped to official `Widget`.
    #[allow(non_upper_case_globals)]
    pub const LayoutDashboard: Self = Self::Widget;
    /// Alias mapped to official `Refresh` (loading spinner).
    #[allow(non_upper_case_globals)]
    pub const LoaderCircle: Self = Self::Refresh;
    /// Alias mapped to official `Remove1`.
    #[allow(non_upper_case_globals)]
    pub const Minus: Self = Self::Remove1;
    /// Alias mapped to official `Theme`.
    #[allow(non_upper_case_globals)]
    pub const Moon: Self = Self::Theme;
    /// Alias mapped to official `Add`.
    #[allow(non_upper_case_globals)]
    pub const Plus: Self = Self::Add;
    /// Alias mapped to official `DisplayBrightness`.
    #[allow(non_upper_case_globals)]
    pub const Sun: Self = Self::DisplayBrightness;
    /// Alias mapped to official `Delete`.
    #[allow(non_upper_case_globals)]
    pub const Trash2: Self = Self::Delete;
    /// Alias mapped to official `ContactsCircle`.
    #[allow(non_upper_case_globals)]
    pub const User: Self = Self::ContactsCircle;
    /// Alias mapped to official `Close1`.
    #[allow(non_upper_case_globals)]
    pub const X: Self = Self::Close1;
}

impl From<&'static str> for IconName {
    fn from(s: &'static str) -> Self {
        Self(SharedString::new_static(s))
    }
}

impl From<String> for IconName {
    fn from(s: String) -> Self {
        Self(SharedString::from(s))
    }
}

impl From<SharedString> for IconName {
    fn from(s: SharedString) -> Self {
        Self(s)
    }
}

impl AsRef<str> for IconName {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl JsValue for IconName {
    fn ts_type(_types: &mut TsTypes) -> String {
        "string".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        SharedString::from_js(value).map(Self)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

/// Official `miuix-icons-symbol` icon registry exported to TSX (`Icons.names()`,
/// `Icons.category(name)`).
#[module]
pub struct Icons;

#[module]
impl Icons {
    /// Returns all 920 official `miuix-icons-symbol` names in alphabetical order.
    pub fn names() -> Vec<SharedString> {
        SYMBOLS
            .iter()
            .map(|s| SharedString::new_static(s.name))
            .collect()
    }

    /// Returns the official symbol category (`"Core"`, `"Content"`, or `"Layout"`).
    pub fn category(name: SharedString) -> SharedString {
        let idx = find_symbol_index(name.as_str());
        SharedString::new_static(SYMBOLS[idx].category.as_str())
    }
}

/// Maps [`Size`] to its semantic icon size token (`icon-size-xs` to `icon-size-lg`).
pub fn icon_size_token(size: Size) -> Token<kind::Length> {
    size.pick(ICON_SIZE_XS, ICON_SIZE_SM, ICON_SIZE_MD, ICON_SIZE_LG)
}

/// Context carrying the default icon [`Size`] inside a control.
#[derive(Debug, Clone, Copy)]
pub struct IconSizeContext(pub Memo<Size>);

/// Provides a default icon [`Size`] for descendant icons without an explicit size.
pub fn provide_icon_size(size: impl Fn() -> Size + 'static) {
    provide_context(IconSizeContext(computed(size)));
    provide_context(IconSideContext(None));
}

/// Reads the ambient icon [`Size`] (defaults to [`Size::Md`]).
pub fn icon_size_here() -> Memo<Size> {
    match use_context::<IconSizeContext>() {
        Some(IconSizeContext(size)) => size,
        None => computed(|| Size::Md),
    }
}

/// Marker context indicating an ancestor sets its own themed text color.
#[derive(Debug, Clone, Copy)]
pub struct TextColorContext;

/// Marks that this component sets a themed text color for descendant icons to inherit.
pub fn provide_text_color() {
    provide_context(TextColorContext);
}

/// Whether an enclosing `nsh-miuix` container sets a themed text color.
pub fn text_color_here() -> bool {
    use_context::<TextColorContext>().is_some()
}

/// Context carrying an explicit icon side length in points.
#[derive(Debug, Clone, Copy)]
pub struct IconSideContext(pub Option<Memo<Points>>);

/// Provides an explicit icon side length in points to descendant icons.
pub fn provide_icon_side(side: impl Fn() -> Points + 'static) {
    provide_context(IconSideContext(Some(computed(side))));
}

/// The props of [`Icon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconProps {
    /// Official `miuix-icons-symbol` icon name (e.g. `"HomeScreen"`, `"Tune"`, `"Close1"`).
    pub name: Prop<IconName>,
    /// Tokenized icon size (`xs`, `sm`, `md`, `lg`); inherits from enclosing control if omitted.
    pub size: Prop<Option<Size>>,
    /// Explicit square size in points (overrides `size` when set).
    pub pixel_size: Prop<Option<f32>>,
    /// Preset variable weight (`"light"`, `"normal"`, `"regular"`, `"medium"`, `"semibold"`, `"bold"`).
    pub weight: Prop<Option<IconWeight>>,
    /// Continuous variable `wght` axis (`150.0`–`700.0`, default `330.0`, overrides `weight`).
    pub wght: Prop<Option<f32>>,
    /// Continuously spin the icon (respects reduced motion).
    #[prop(default)]
    pub spin: Prop<bool>,
    /// Shared element key for cross-screen hero transitions (`nsh 0.10.0+`).
    pub shared_element: Prop<Option<SharedString>>,
    /// Shared element scope isolating keys within a named namespace (`nsh 0.11+`).
    pub shared_scope: Prop<Option<SharedString>>,
    /// How content follows bounds during a shared-element transition (`"layout"`, `"clip"`, or `"scale"`; `nsh 0.11+`).
    #[prop(default)]
    pub shared_resize: Prop<nsh_core::SharedResize>,
}

/// Renders an official `miuix-icons-symbol` variable vector glyph that follows
/// the enclosing text color (falling back to Miuix `on-surface`).
#[component]
pub fn Icon(props: IconProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let here = icon_size_here();
    let part = use_context::<IconSideContext>().and_then(|IconSideContext(side)| side);
    let side = move || {
        if let Some(exact) = props.pixel_size.get() {
            return px(exact.max(1.0));
        }
        match (props.size.get(), part) {
            (Some(size), _) => t.length(icon_size_token(size)),
            (None, Some(side)) => side.get(),
            (None, None) => t.length(icon_size_token(here.get())),
        }
    };
    let resolved_wght = move || {
        props
            .wght
            .get()
            .or_else(|| props.weight.get().map(IconWeight::wght))
            .unwrap_or(WEIGHT_REGULAR)
    };
    // Only allocate a spin animation & `.bind_rotate` when `spin` is actually enabled!
    // Unconditional `.bind_rotate` on non-spinning icons marks the wrapper `never_culled = true`
    // while its inner `Canvas` stays `never_culled = false`, triggering `nsh-core` `pace_hold`
    // blank tiles once >64 icons mount on `IconPage`.
    let el = canvas(move || cached_symbol_drawing(props.name.get().as_str(), resolved_wght()))
        .w(side)
        .h(side)
        .flex_shrink_0();
    let shared_el = props.shared_element;
    let shared_sc = props.shared_scope;
    let shared_rs = props.shared_resize;
    let mut wrapped = view()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .shared_element(move || {
            shared_el
                .get()
                .map(|s| std::sync::Arc::<str>::from(s.as_ref()))
        })
        .shared_scope(move || {
            shared_sc
                .get()
                .map(|s| std::sync::Arc::<str>::from(s.as_ref()))
        })
        .shared_resize(move || shared_rs.get())
        .shared_transition(move || {
            (shared_el.get().is_some() && !reduce_motion()).then_some(
                nsh_core::LayoutTransition::spring(motion::MotionTokens::nav_push()),
            )
        })
        .child(el);
    if props.spin.get_untracked() {
        let spin_val = motion::spin_angle(move || props.spin.get(), 900.0);
        wrapped = wrapped.bind_rotate(&spin_val);
    }
    if text_color_here() {
        wrapped
    } else {
        wrapped.text_color(move || t.color(ON_SURFACE))
    }
}

pub(crate) fn icon_view(
    _t: Theme,
    name: impl Fn() -> IconName + 'static,
    side: impl Fn() -> Points + Copy + 'static,
) -> CanvasView {
    icon_view_wght(_t, name, side, WEIGHT_REGULAR)
}

/// Renders an official `miuix-icons-symbol` glyph at an explicit variable `wght`
/// (e.g. `WEIGHT_MAX = 700.0` for Miuix's compact rounded `Ok` checkmark).
pub(crate) fn icon_view_wght(
    _t: Theme,
    name: impl Fn() -> IconName + 'static,
    side: impl Fn() -> Points + Copy + 'static,
    wght: f32,
) -> CanvasView {
    canvas(move || cached_symbol_drawing(name().as_str(), wght))
        .w(side)
        .h(side)
        .flex_shrink_0()
}
