//! Pure-Rust color token palette, static theme tables, `ThemeResolver`, packed
//! `0.25 px` vector IR registry, TUI fallbacks, and `AccessKit` labels for Sharbh
//! (`brand/tokens.toml`, `brand/DESIGN.md`, `brand/ICONOGRAPHY.md`, `specs/surfaces.md` §2.7).
//!
//! Contains zero network calls, zero filesystem I/O, zero runtime font fetches, and compiles cleanly on `wasm32`.

#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

pub mod community;
pub mod file_icons;
pub mod glyphs;
pub mod ir;
pub mod nerd_vectors;
pub mod palette;
pub mod repo_icon;
pub mod theme;
pub mod trinity_vectors;
pub mod ui_icons;

pub use community::{
    ALL_CATALOG, COMMUNITY_COUNT, COMMUNITY_FAMILY_COUNT, COMMUNITY_SCHEMA_SHA256, COMMUNITY_SEEDS,
    COMMUNITY_TABLE_BYTES, CVD_SEMANTIC_OVERLAY, CommunitySeed, CommunityThemeId,
    CvdSemanticOverlay, ResolvedThemeRef, ThemePalette, ThemeRef, palette_for,
};
pub use file_icons::{
    FILE_ICON_SPECS, FileIcon, FileIconSpec, FileTint, MAX_FILE_ICON_PATH_BYTES, ResolvedFileIcon,
    lookup_file_icon, resolve_file_icon, total_file_vector_bytes,
};
pub use glyphs::{
    GlyphGroup, GlyphSpec, IconMode, SHARBH_PUA_END, SHARBH_PUA_START, group_specs,
    resolve_reduced_motion, total_embedded_bytes,
};
pub use ir::{
    IconStyle, IrError, OpticalSize, PaintMode, TessellatedFill, TessellatedIcon,
    TessellatedStroke, VectorCmd, VectorIter, is_bidi_control, render_android_vector_drawable,
    render_svg, render_svg_inner, render_svg_sprite, render_svg_symbol, tessellate_icon,
    validate_bytecode,
};
pub use nerd_vectors::{
    NERD_V3_COMPAT_VECTORS, lookup_nerd_vector, total_nerd_vector_bytes, unique_nerd_vector_bytes,
};
pub use palette::{
    APCA_LC_BODY_MIN, APCA_LC_CODE_MIN, APCA_LC_HC_MIN, APCA_LC_UI_MIN, ColorToken, Rgb,
    ThemeVariant, apca_lc, apca_lc_abs, contrast_ratio, meets_apca_body, meets_apca_code,
    meets_apca_hc, meets_apca_ui, meets_wcag_aa, meets_wcag_aaa, relative_luminance,
};
pub use repo_icon::{
    MAX_JPEG_SEGMENTS, MAX_REPO_ICON_DIM, MAX_REPO_ICON_RASTER_BYTES, MAX_REPO_ICON_SVG_BYTES,
    MAX_REPO_ICON_SVG_DEPTH, MAX_REPO_ICON_SVG_ELEMENTS, REPO_ICON_CANDIDATES, RepoIconError,
    RepoIconFormat, ValidatedRepoIcon, select_repo_icon, validate_repo_icon,
};
pub use trinity_vectors::{TRINITY_VECTORS, lookup_trinity_vector, total_trinity_vector_bytes};
pub use ui_icons::{UI_ICON_SPECS, UiIcon, UiIconSpec, lookup_ui_icon, total_ui_vector_bytes};

use glyphs::{ALL_GLYPH_SPECS, GLYPH_ENTRIES};

/// Typed enum covering all `55` frozen Sharbh Trinity glyphs (`U+E900..=U+E936`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum TrinityIcon {
    SharbhMark,
    SharbhMono,
    SharbhTrishula,
    SharbhChangeId,
    SharbhCheckpoint,
    SharbhOracle,
    SharbhEgressLattice,
    SharbhSteLint,
    SharbhLease,
    AgentIdle,
    AgentThinking,
    AgentRunningTool,
    AgentAwaitingApproval,
    AgentBlocked,
    AgentCompleted,
    AgentCrashed,
    AutonomyManual,
    AutonomyPair,
    AutonomyWave,
    AutonomyDarkFactory,
    SandboxTier1,
    SandboxTier2,
    SandboxTier3,
    EgressAirgap,
    EgressLan,
    EgressInternet,
    ContextTainted,
    VerifyPass,
    VerifyFail,
    VerifyUnknown,
    VerifyTimeout,
    VerifyResourceExhausted,
    VerifyCancelled,
    VerifySkipped,
    VerifyNotApplicable,
    BreakerOpen,
    NonReversible,
    VoiceOff,
    VoiceVadStandby,
    VoiceWakingModel,
    VoiceMicLive,
    LiveAvCollab,
    ClusterBurst,
    DegradedQueued,
    LocalFull,
    TaskBacklog,
    TaskTodo,
    TaskInProgress,
    TaskInReview,
    TaskBlocked,
    TaskDone,
    TaskCancelled,
    ReducedMotionWait,
    ShulniLang,
    PrangriGui,
}

impl TrinityIcon {
    /// All `55` frozen Trinity glyphs in canonical `U+E900..=U+E936` order.
    pub const ALL: [Self; 55] = [
        Self::SharbhMark,
        Self::SharbhMono,
        Self::SharbhTrishula,
        Self::SharbhChangeId,
        Self::SharbhCheckpoint,
        Self::SharbhOracle,
        Self::SharbhEgressLattice,
        Self::SharbhSteLint,
        Self::SharbhLease,
        Self::AgentIdle,
        Self::AgentThinking,
        Self::AgentRunningTool,
        Self::AgentAwaitingApproval,
        Self::AgentBlocked,
        Self::AgentCompleted,
        Self::AgentCrashed,
        Self::AutonomyManual,
        Self::AutonomyPair,
        Self::AutonomyWave,
        Self::AutonomyDarkFactory,
        Self::SandboxTier1,
        Self::SandboxTier2,
        Self::SandboxTier3,
        Self::EgressAirgap,
        Self::EgressLan,
        Self::EgressInternet,
        Self::ContextTainted,
        Self::VerifyPass,
        Self::VerifyFail,
        Self::VerifyUnknown,
        Self::VerifyTimeout,
        Self::VerifyResourceExhausted,
        Self::VerifyCancelled,
        Self::VerifySkipped,
        Self::VerifyNotApplicable,
        Self::BreakerOpen,
        Self::NonReversible,
        Self::VoiceOff,
        Self::VoiceVadStandby,
        Self::VoiceWakingModel,
        Self::VoiceMicLive,
        Self::LiveAvCollab,
        Self::ClusterBurst,
        Self::DegradedQueued,
        Self::LocalFull,
        Self::TaskBacklog,
        Self::TaskTodo,
        Self::TaskInProgress,
        Self::TaskInReview,
        Self::TaskBlocked,
        Self::TaskDone,
        Self::TaskCancelled,
        Self::ReducedMotionWait,
        Self::ShulniLang,
        Self::PrangriGui,
    ];

    /// Zero-based index into `ALL_GLYPH_SPECS` and `TRINITY_VECTORS`.
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Returns the static specification for this Trinity glyph.
    #[must_use]
    pub const fn spec(self) -> &'static GlyphSpec {
        &ALL_GLYPH_SPECS[self as usize]
    }

    /// Returns the canonical kebab-case glyph ID.
    #[must_use]
    pub const fn id(self) -> &'static str {
        self.spec().id
    }

    /// Returns the packed vector IR bytecode slice.
    #[must_use]
    pub const fn vector(self) -> &'static [u8] {
        self.spec().vector
    }

    /// Returns the PUA codepoint inside `U+E900..=U+E936`.
    #[must_use]
    pub const fn pua(self) -> u32 {
        SHARBH_PUA_START + (self as u32)
    }

    /// Renders this Trinity glyph as an SVG string at the requested optical size and style.
    #[must_use]
    pub fn render_svg(self, size: OpticalSize, style: IconStyle) -> String {
        self.spec().render_svg(size, style)
    }

    /// Tessellates this Trinity glyph into pixel-space stroke and fill contours.
    #[must_use]
    pub fn tessellate(self, size: OpticalSize, style: IconStyle) -> TessellatedIcon {
        tessellate_icon(self.vector(), size, style)
    }
}

/// Unified typed identifier covering Tier 1 (`TrinityIcon`) and Tier 2 (`UiIcon`, `FileIcon`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconId {
    Trinity(TrinityIcon),
    Ui(UiIcon),
    File(FileIcon),
}

impl IconId {
    /// Returns the canonical kebab-case icon ID.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Trinity(icon) => icon.id(),
            Self::Ui(icon) => icon.id(),
            Self::File(icon) => icon.id(),
        }
    }

    /// Returns the packed vector IR bytecode slice.
    #[must_use]
    pub const fn vector(self) -> &'static [u8] {
        match self {
            Self::Trinity(icon) => icon.vector(),
            Self::Ui(icon) => icon.vector(),
            Self::File(icon) => icon.vector(),
        }
    }

    /// Returns the ASD-STE100 `AccessKit` label.
    #[must_use]
    pub const fn a11y_label(self) -> &'static str {
        match self {
            Self::Trinity(icon) => icon.spec().a11y_label,
            Self::Ui(icon) => icon.a11y_label(),
            Self::File(icon) => icon.a11y_label(),
        }
    }

    /// Renders this icon as an SVG string at the requested optical size and style.
    #[must_use]
    pub fn render_svg(self, size: OpticalSize, style: IconStyle) -> String {
        render_svg(self.vector(), size, style)
    }

    /// Tessellates this icon into pixel-space stroke and fill contours.
    #[must_use]
    pub fn tessellate(self, size: OpticalSize, style: IconStyle) -> TessellatedIcon {
        tessellate_icon(self.vector(), size, style)
    }
}

/// Resolves a non-alarm [`FileTint`] onto the active theme's [`theme::SyntaxTokens`].
#[must_use]
pub const fn resolve_file_tint(tint: FileTint, syntax: &theme::SyntaxTokens) -> theme::Rgba8 {
    match tint {
        FileTint::Keyword => syntax.keyword,
        FileTint::KeywordControl => syntax.keyword_control,
        FileTint::Function => syntax.function,
        FileTint::TypeName => syntax.type_name,
        FileTint::String => syntax.string,
        FileTint::Number => syntax.number,
        FileTint::Constant => syntax.constant,
        FileTint::Comment => syntax.comment,
        FileTint::Operator => syntax.operator,
        FileTint::Property => syntax.property,
        FileTint::Attribute => syntax.attribute,
        FileTint::MacroCall => syntax.macro_call,
        FileTint::Tag => syntax.tag,
    }
}

/// Looks up packed vector bytecode across Trinity (`55`), UI (`158`), File (`100`), and Nerd v3 (`421`).
#[must_use]
pub fn lookup_any_vector(id: &str) -> Option<&'static [u8]> {
    DefaultIconRegistry::new()
        .lookup(id)
        .map(|s| s.vector)
        .or_else(|| lookup_ui_icon(id).map(|s| s.vector))
        .or_else(|| lookup_file_icon(id).map(|s| s.vector))
        .or_else(|| lookup_nerd_vector(id))
}

/// Canonical glyph registry trait (`specs/surfaces.md` Section 2.7).
pub trait IconRegistry: Send + Sync {
    /// Looks up a glyph by canonical ID or icon alias.
    fn lookup(&self, id: &str) -> Option<&'static GlyphSpec>;

    /// Resolves the terminal text symbol for a glyph and mode.
    fn text_symbol(&self, id: &str, mode: IconMode) -> &'static str;

    /// Returns all registered canonical glyph specifications.
    fn all_specs(&self) -> &'static [GlyphSpec];
}

/// Zero-size default registry backed by compile-time embedded Sharbh glyphs.
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultIconRegistry;

impl DefaultIconRegistry {
    /// Creates a handle to the static embedded glyph registry.
    pub const fn new() -> Self {
        Self
    }

    /// Returns `(symbol, a11y_label, color)` so status never relies on color alone (`INV-SURF-13`).
    pub fn status_label(
        &self,
        id: &str,
        mode: IconMode,
        reduced_motion: bool,
    ) -> Option<(&'static str, &'static str, ColorToken)> {
        let resolved_id = resolve_reduced_motion(id, reduced_motion);
        let spec = self.lookup(resolved_id)?;
        let symbol = match mode {
            IconMode::AsciiOnly => spec.tui_ascii,
            IconMode::BmpUnicode => spec.tui_unicode,
            IconMode::NerdFontOptIn => spec.tui_nerd_font,
        };
        Some((symbol, spec.a11y_label, spec.color))
    }
}

impl IconRegistry for DefaultIconRegistry {
    fn lookup(&self, id: &str) -> Option<&'static GlyphSpec> {
        GLYPH_ENTRIES
            .iter()
            .position(|entry| entry.spec.id == id || entry.alias == Some(id))
            .and_then(|idx| ALL_GLYPH_SPECS.get(idx))
    }

    fn text_symbol(&self, id: &str, mode: IconMode) -> &'static str {
        let Some(spec) = self.lookup(id) else {
            return "?";
        };
        match mode {
            IconMode::AsciiOnly => spec.tui_ascii,
            IconMode::BmpUnicode => spec.tui_unicode,
            IconMode::NerdFontOptIn => spec.tui_nerd_font,
        }
    }

    fn all_specs(&self) -> &'static [GlyphSpec] {
        ALL_GLYPH_SPECS
    }
}
