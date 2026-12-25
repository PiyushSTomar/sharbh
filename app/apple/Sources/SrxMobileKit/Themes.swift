import Foundation

/// Compiled Sharbh schema v2 theme identifiers matching `brand/generated/tokens.rs`.
public enum SrxThemeId: String, CaseIterable, Identifiable, Sendable {
    case sharbhDark = "sharbh-dark"
    case sharbhLight = "sharbh-light"
    case patraDark = "patra-dark"
    case patraLight = "patra-light"
    case sandhyaDark = "sandhya-dark"
    case sandhyaLight = "sandhya-light"
    case shunyaDark = "shunya-dark"
    case shunyaLight = "shunya-light"
    case sutraDark = "sutra-dark"
    case sutraLight = "sutra-light"
    case aranyaDark = "aranya-dark"
    case aranyaLight = "aranya-light"
    case nalandaDark = "nalanda-dark"
    case nalandaLight = "nalanda-light"
    case yantraDark = "yantra-dark"
    case yantraLight = "yantra-light"
    case shulniDark = "shulni-dark"
    case shulniLight = "shulni-light"
    case prangriDark = "prangri-dark"
    case prangriLight = "prangri-light"
    case hcDark = "hc-dark"
    case hcLight = "hc-light"

    public var id: String { rawValue }
    public var slug: String { rawValue }

    public var isDark: Bool {
        rawValue.hasSuffix("-dark")
    }

    /// Resolves canonical 22-theme slugs, bare family slugs, and legacy aliases.
    public static func fromSlug(_ raw: String) -> SrxThemeId {
        let normalized = raw.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        if let exact = SrxThemeId(rawValue: normalized) {
            return exact
        }
        switch normalized {
        case "dark", "sharbh": return .sharbhDark
        case "light": return .sharbhLight
        case "parchment": return .patraLight
        case "patra": return .patraDark
        case "twilight", "sandhya": return .sandhyaDark
        case "oled", "shunya": return .shunyaDark
        case "sutra": return .sutraDark
        case "aranya": return .aranyaDark
        case "nalanda": return .nalandaDark
        case "yantra": return .yantraDark
        case "shulni": return .shulniDark
        case "prangri": return .prangriDark
        default: return .sharbhDark
        }
    }
}

/// Platform-neutral palette unpacked strictly from Rust `SrxMobileAppearanceDto` tokens.
///
/// Zero duplicated palette tables live in Swift.
public struct SrxThemeColors: Equatable, Sendable {
    public let backgroundHex: UInt32
    public let surfaceHex: UInt32
    public let borderHex: UInt32
    public let primaryHex: UInt32
    public let secondaryHex: UInt32
    public let errorHex: UInt32
    public let foregroundHex: UInt32
    public let isDark: Bool

    public let capsuleCedarBgRgba: UInt32
    public let capsuleCedarFgRgba: UInt32
    public let capsuleCedarBorderRgba: UInt32
    public let capsuleTaintedBgRgba: UInt32
    public let capsuleTaintedFgRgba: UInt32
    public let capsuleTaintedBorderRgba: UInt32
    public let capsuleTvBgRgba: UInt32
    public let capsuleTvFgRgba: UInt32
    public let capsuleTvBorderRgba: UInt32

    public static func fromAppearance(_ dto: SrxMobileAppearanceDto) -> SrxThemeColors {
        SrxThemeColors(
            backgroundHex: dto.bgCanvasRgba >> 8,
            surfaceHex: dto.bgElevatedRgba >> 8,
            borderHex: dto.borderDefaultRgba >> 8,
            primaryHex: dto.accentPrimaryRgba >> 8,
            secondaryHex: dto.statusInfoRgba >> 8,
            errorHex: dto.statusFailRgba >> 8,
            foregroundHex: dto.fgPrimaryRgba >> 8,
            isDark: dto.isDark,
            capsuleCedarBgRgba: dto.capsuleCedarBgRgba,
            capsuleCedarFgRgba: dto.capsuleCedarFgRgba,
            capsuleCedarBorderRgba: dto.capsuleCedarBorderRgba,
            capsuleTaintedBgRgba: dto.capsuleTaintedBgRgba,
            capsuleTaintedFgRgba: dto.capsuleTaintedFgRgba,
            capsuleTaintedBorderRgba: dto.capsuleTaintedBorderRgba,
            capsuleTvBgRgba: dto.capsuleTvBgRgba,
            capsuleTvFgRgba: dto.capsuleTvFgRgba,
            capsuleTvBorderRgba: dto.capsuleTvBorderRgba
        )
    }

    /// Resolves canonical colors by querying the Rust `srx_mobile` core over the frozen C-ABI.
    public static func resolve(_ id: SrxThemeId, cvdSafe: Bool = false) -> SrxThemeColors {
        let bridge = SrxMobileBridge()
        if let dto = try? bridge.setAppearance(
            themeSlug: id.slug,
            cvdSafe: cvdSafe,
            density: .normal,
            fidelityU8: nil
        ) {
            return fromAppearance(dto)
        }
        return SrxThemeColors(
            backgroundHex: 0,
            surfaceHex: 0,
            borderHex: 0,
            primaryHex: 0,
            secondaryHex: 0,
            errorHex: 0,
            foregroundHex: id.isDark ? 0xFFFFFF : 0x000000,
            isDark: id.isDark,
            capsuleCedarBgRgba: 0,
            capsuleCedarFgRgba: 0,
            capsuleCedarBorderRgba: 0,
            capsuleTaintedBgRgba: 0,
            capsuleTaintedFgRgba: 0,
            capsuleTaintedBorderRgba: 0,
            capsuleTvBgRgba: 0,
            capsuleTvFgRgba: 0,
            capsuleTvBorderRgba: 0
        )
    }
}
