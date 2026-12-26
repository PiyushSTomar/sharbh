import Foundation

/// Minimal `postcard` encoder matching `srx_mobile` wire format.
enum SrxPostcardEncoder {
    static func writeVarint(_ value: UInt64, into out: inout Data) {
        var n = value
        while n >= 0x80 {
            out.append(UInt8((n & 0x7F) | 0x80))
            n >>= 7
        }
        out.append(UInt8(n))
    }

    static func writeBool(_ value: Bool, into out: inout Data) {
        out.append(value ? 1 : 0)
    }

    static func writeU8(_ value: UInt8, into out: inout Data) {
        out.append(value)
    }

    static func writeString(_ value: String, into out: inout Data) {
        let utf8 = Array(value.utf8)
        writeVarint(UInt64(utf8.count), into: &out)
        out.append(contentsOf: utf8)
    }

    static func writeBytes(_ data: Data, into out: inout Data) {
        writeVarint(UInt64(data.count), into: &out)
        out.append(data)
    }

    static func writeFixed16(_ bytes: [UInt8], into out: inout Data) throws {
        guard bytes.count == 16 else {
            throw SrxMobileError.invalidArgument
        }
        out.append(contentsOf: bytes)
    }

    static func writeOptionalU8(_ value: UInt8?, into out: inout Data) {
        if let v = value {
            out.append(1)
            out.append(v)
        } else {
            out.append(0)
        }
    }
}

/// Minimal `postcard` decoder matching `srx_mobile` wire format.
struct SrxPostcardDecoder {
    private let bytes: [UInt8]
    private var offset: Int = 0

    init(_ data: Data) {
        self.bytes = Array(data)
    }

    mutating func readU8() throws -> UInt8 {
        guard offset < bytes.count else {
            throw SrxMobileError.decodeError
        }
        let b = bytes[offset]
        offset += 1
        return b
    }

    mutating func readBool() throws -> Bool {
        let b = try readU8()
        guard b <= 1 else {
            throw SrxMobileError.decodeError
        }
        return b == 1
    }

    mutating func readVarint() throws -> UInt64 {
        var result: UInt64 = 0
        var shift: UInt64 = 0
        for _ in 0..<10 {
            let b = try readU8()
            result |= UInt64(b & 0x7F) << shift
            if (b & 0x80) == 0 {
                return result
            }
            shift += 7
        }
        throw SrxMobileError.decodeError
    }

    mutating func readU16() throws -> UInt16 {
        let v = try readVarint()
        guard v <= UInt64(UInt16.max) else {
            throw SrxMobileError.decodeError
        }
        return UInt16(v)
    }

    mutating func readU32() throws -> UInt32 {
        let v = try readVarint()
        guard v <= UInt64(UInt32.max) else {
            throw SrxMobileError.decodeError
        }
        return UInt32(v)
    }

    mutating func readString() throws -> String {
        let len = try readVarint()
        guard len <= UInt64(bytes.count - offset) else {
            throw SrxMobileError.decodeError
        }
        let count = Int(len)
        let slice = bytes[offset..<(offset + count)]
        offset += count
        guard let text = String(bytes: slice, encoding: .utf8) else {
            throw SrxMobileError.decodeError
        }
        return text
    }

    mutating func readOptionalString() throws -> String? {
        let tag = try readU8()
        switch tag {
        case 0: return nil
        case 1: return try readString()
        default: throw SrxMobileError.decodeError
        }
    }

    mutating func readBytes() throws -> Data {
        let len = try readVarint()
        guard len <= UInt64(bytes.count - offset) else {
            throw SrxMobileError.decodeError
        }
        let count = Int(len)
        let data = Data(bytes[offset..<(offset + count)])
        offset += count
        return data
    }

    mutating func readFixed16() throws -> [UInt8] {
        guard bytes.count - offset >= 16 else {
            throw SrxMobileError.decodeError
        }
        let out = Array(bytes[offset..<(offset + 16)])
        offset += 16
        return out
    }

    var isAtEnd: Bool {
        offset == bytes.count
    }
}

/// Orthogonal 3-mode UI spacing density (`0=Compact, 1=Normal, 2=Comfortable`).
public enum SrxUiDensity: UInt8, CaseIterable, Identifiable, Sendable {
    case compact = 0
    case normal = 1
    case comfortable = 2

    public var id: UInt8 { rawValue }

    public var label: String {
        switch self {
        case .compact: return "Compact"
        case .normal: return "Normal"
        case .comfortable: return "Comfortable"
        }
    }
}

/// Group filter chip for the searchable theme picker sheet.
public enum SrxThemeGroupFilter: String, CaseIterable, Identifiable, Sendable {
    case all = "All"
    case trinity = "Trinity"
    case community = "Community"

    public var id: String { rawValue }
}

/// Polarity filter chip for the searchable theme picker sheet.
public enum SrxThemePolarityFilter: String, CaseIterable, Identifiable, Sendable {
    case all = "All"
    case dark = "Dark"
    case light = "Light"
    case highContrast = "HC"

    public var id: String { rawValue }
}

/// One theme catalog entry returned by `MobileRequest::ListThemes`.
public struct SrxMobileThemeEntry: Equatable, Identifiable, Sendable {
    public var id: String { slug }
    public let slug: String
    public let displayName: String
    public let family: String
    public let group: String
    public let isDark: Bool
    public let isHighContrast: Bool
    /// Packed `0xRRGGBBAA` canvas preview color.
    public let swatchBgRgba: UInt32
    /// Packed `0xRRGGBBAA` primary accent preview color.
    public let swatchAccentRgba: UInt32
    /// Packed `0xRRGGBBAA` foreground preview color.
    public let swatchFgRgba: UInt32

    public init(
        slug: String,
        displayName: String,
        family: String,
        group: String,
        isDark: Bool,
        isHighContrast: Bool,
        swatchBgRgba: UInt32,
        swatchAccentRgba: UInt32,
        swatchFgRgba: UInt32
    ) {
        self.slug = slug
        self.displayName = displayName
        self.family = family
        self.group = group
        self.isDark = isDark
        self.isHighContrast = isHighContrast
        self.swatchBgRgba = swatchBgRgba
        self.swatchAccentRgba = swatchAccentRgba
        self.swatchFgRgba = swatchFgRgba
    }

    static func decode(from decoder: inout SrxPostcardDecoder) throws -> Self {
        Self(
            slug: try decoder.readString(),
            displayName: try decoder.readString(),
            family: try decoder.readString(),
            group: try decoder.readString(),
            isDark: try decoder.readBool(),
            isHighContrast: try decoder.readBool(),
            swatchBgRgba: try decoder.readU32(),
            swatchAccentRgba: try decoder.readU32(),
            swatchFgRgba: try decoder.readU32()
        )
    }

    public func matches(
        query: String,
        groupFilter: SrxThemeGroupFilter,
        polarityFilter: SrxThemePolarityFilter
    ) -> Bool {
        switch groupFilter {
        case .all:
            break
        case .trinity:
            if group.lowercased() != "trinity" { return false }
        case .community:
            if group.lowercased() != "community" { return false }
        }
        switch polarityFilter {
        case .all:
            break
        case .dark:
            if !isDark { return false }
        case .light:
            if isDark { return false }
        case .highContrast:
            if !isHighContrast { return false }
        }
        let q = query.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        if q.isEmpty { return true }
        return displayName.lowercased().contains(q)
            || slug.lowercased().contains(q)
            || family.lowercased().contains(q)
            || group.lowercased().contains(q)
    }
}

/// Resolved appearance snapshot returned by `srx_mobile` over the frozen ABI-v1 bridge.
///
/// All colors are packed `0xRRGGBBAA` values sourced from `srx-icons::theme::spec_for`.
public struct SrxMobileAppearanceDto: Equatable, Sendable {
    public let themeSlug: String
    public let isDark: Bool
    public let cvdSafe: Bool
    public let densityU8: UInt8
    public let densityCardPadPx: UInt16
    public let densitySectionGapPx: UInt16
    public let densityItemGapPx: UInt16
    public let densityRowHPx: UInt16
    public let touchTargetIosPt: UInt16
    public let touchTargetAndroidDp: UInt16
    public let tvTouchTargetPt: UInt16
    public let fidelityU8: UInt8
    public let clampReason: String?
    public let bgCanvasRgba: UInt32
    public let bgElevatedRgba: UInt32
    public let bgRecessedRgba: UInt32
    public let fgPrimaryRgba: UInt32
    public let fgMutedRgba: UInt32
    public let borderDefaultRgba: UInt32
    public let accentPrimaryRgba: UInt32
    public let statusPassRgba: UInt32
    public let statusWarnRgba: UInt32
    public let statusFailRgba: UInt32
    public let statusInfoRgba: UInt32
    public let capsuleCedarBgRgba: UInt32
    public let capsuleCedarFgRgba: UInt32
    public let capsuleCedarBorderRgba: UInt32
    public let capsuleTaintedBgRgba: UInt32
    public let capsuleTaintedFgRgba: UInt32
    public let capsuleTaintedBorderRgba: UInt32
    public let capsuleTvBgRgba: UInt32
    public let capsuleTvFgRgba: UInt32
    public let capsuleTvBorderRgba: UInt32

    public var density: SrxUiDensity {
        SrxUiDensity(rawValue: densityU8) ?? .normal
    }

    static func decode(from decoder: inout SrxPostcardDecoder) throws -> Self {
        Self(
            themeSlug: try decoder.readString(),
            isDark: try decoder.readBool(),
            cvdSafe: try decoder.readBool(),
            densityU8: try decoder.readU8(),
            densityCardPadPx: try decoder.readU16(),
            densitySectionGapPx: try decoder.readU16(),
            densityItemGapPx: try decoder.readU16(),
            densityRowHPx: try decoder.readU16(),
            touchTargetIosPt: try decoder.readU16(),
            touchTargetAndroidDp: try decoder.readU16(),
            tvTouchTargetPt: try decoder.readU16(),
            fidelityU8: try decoder.readU8(),
            clampReason: try decoder.readOptionalString(),
            bgCanvasRgba: try decoder.readU32(),
            bgElevatedRgba: try decoder.readU32(),
            bgRecessedRgba: try decoder.readU32(),
            fgPrimaryRgba: try decoder.readU32(),
            fgMutedRgba: try decoder.readU32(),
            borderDefaultRgba: try decoder.readU32(),
            accentPrimaryRgba: try decoder.readU32(),
            statusPassRgba: try decoder.readU32(),
            statusWarnRgba: try decoder.readU32(),
            statusFailRgba: try decoder.readU32(),
            statusInfoRgba: try decoder.readU32(),
            capsuleCedarBgRgba: try decoder.readU32(),
            capsuleCedarFgRgba: try decoder.readU32(),
            capsuleCedarBorderRgba: try decoder.readU32(),
            capsuleTaintedBgRgba: try decoder.readU32(),
            capsuleTaintedFgRgba: try decoder.readU32(),
            capsuleTaintedBorderRgba: try decoder.readU32(),
            capsuleTvBgRgba: try decoder.readU32(),
            capsuleTvFgRgba: try decoder.readU32(),
            capsuleTvBorderRgba: try decoder.readU32()
        )
    }
}

public extension SrxMobileBridge {
    /// Wire discriminants matching tail-appended `MobileRequest` / `MobileResponse` variants.
    private enum WireTag {
        static let surfaceInfo: UInt64 = 4
        static let getAppearance: UInt64 = 19
        static let setAppearance: UInt64 = 20
        static let listThemes: UInt64 = 21

        static let surfaceAck: UInt64 = 4
        static let appearanceSnapshot: UInt64 = 16
        static let themeCatalog: UInt64 = 17
    }

    /// Declares the active surface (`SurfaceKind::Mobile = 5` or `SurfaceKind::TvKiosk = 7`).
    func setSurface(tvKiosk: Bool) throws {
        var req = Data()
        SrxPostcardEncoder.writeVarint(WireTag.surfaceInfo, into: &req)
        SrxPostcardEncoder.writeU8(tvKiosk ? 7 : 5, into: &req)
        let raw = try sendFrame(req)
        var dec = SrxPostcardDecoder(raw)
        let tag = try dec.readVarint()
        guard tag == WireTag.surfaceAck else {
            throw SrxMobileError.decodeError
        }
        _ = try dec.readU8()
        guard dec.isAtEnd else {
            throw SrxMobileError.decodeError
        }
    }

    /// Queries the resolved appearance snapshot from the Rust core.
    func getAppearance() throws -> SrxMobileAppearanceDto {
        var req = Data()
        SrxPostcardEncoder.writeVarint(WireTag.getAppearance, into: &req)
        let raw = try sendFrame(req)
        var dec = SrxPostcardDecoder(raw)
        let tag = try dec.readVarint()
        guard tag == WireTag.appearanceSnapshot else {
            throw SrxMobileError.decodeError
        }
        let dto = try SrxMobileAppearanceDto.decode(from: &dec)
        guard dec.isAtEnd else {
            throw SrxMobileError.decodeError
        }
        return dto
    }

    /// Updates theme, CVD-safe mode, density, and optional fidelity inside the Rust core.
    func setAppearance(
        themeSlug: String,
        cvdSafe: Bool,
        density: SrxUiDensity,
        fidelityU8: UInt8? = nil
    ) throws -> SrxMobileAppearanceDto {
        var req = Data()
        SrxPostcardEncoder.writeVarint(WireTag.setAppearance, into: &req)
        SrxPostcardEncoder.writeString(themeSlug, into: &req)
        SrxPostcardEncoder.writeBool(cvdSafe, into: &req)
        SrxPostcardEncoder.writeU8(density.rawValue, into: &req)
        SrxPostcardEncoder.writeOptionalU8(fidelityU8, into: &req)
        let raw = try sendFrame(req)
        var dec = SrxPostcardDecoder(raw)
        let tag = try dec.readVarint()
        guard tag == WireTag.appearanceSnapshot else {
            throw SrxMobileError.decodeError
        }
        let dto = try SrxMobileAppearanceDto.decode(from: &dec)
        guard dec.isAtEnd else {
            throw SrxMobileError.decodeError
        }
        return dto
    }

    /// Returns the grouped theme catalog from the Rust core with swatch colors.
    func listThemes() throws -> [SrxMobileThemeEntry] {
        var req = Data()
        SrxPostcardEncoder.writeVarint(WireTag.listThemes, into: &req)
        let raw = try sendFrame(req)
        var dec = SrxPostcardDecoder(raw)
        let tag = try dec.readVarint()
        guard tag == WireTag.themeCatalog else {
            throw SrxMobileError.decodeError
        }
        let count = try dec.readVarint()
        guard count <= 1_024 else {
            throw SrxMobileError.decodeError
        }
        var items: [SrxMobileThemeEntry] = []
        items.reserveCapacity(Int(count))
        for _ in 0..<count {
            items.append(try SrxMobileThemeEntry.decode(from: &dec))
        }
        guard dec.isAtEnd else {
            throw SrxMobileError.decodeError
        }
        return items
    }
}
