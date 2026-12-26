package dev.sharbh.app.ffi

import java.io.ByteArrayOutputStream

/** Minimal `postcard` encoder matching `srx_mobile` wire format. */
internal class SrxPostcardEncoder {
    private val out = ByteArrayOutputStream()

    fun writeVarint(value: ULong): SrxPostcardEncoder {
        var n = value
        while (n >= 0x80UL) {
            out.write(((n and 0x7FUL) or 0x80UL).toInt())
            n = n shr 7
        }
        out.write(n.toInt())
        return this
    }

    fun writeBool(value: Boolean): SrxPostcardEncoder {
        out.write(if (value) 1 else 0)
        return this
    }

    fun writeU8(value: UByte): SrxPostcardEncoder {
        out.write(value.toInt())
        return this
    }

    fun writeString(value: String): SrxPostcardEncoder {
        val bytes = value.toByteArray(Charsets.UTF_8)
        writeVarint(bytes.size.toULong())
        out.write(bytes)
        return this
    }

    fun writeBytes(value: ByteArray): SrxPostcardEncoder {
        writeVarint(value.size.toULong())
        out.write(value)
        return this
    }

    fun writeFixed16(value: ByteArray): SrxPostcardEncoder {
        require(value.size == 16) { "fixed [u8; 16] requires exactly 16 bytes" }
        out.write(value)
        return this
    }

    fun writeOptionalU8(value: UByte?): SrxPostcardEncoder {
        if (value != null) {
            out.write(1)
            out.write(value.toInt())
        } else {
            out.write(0)
        }
        return this
    }

    fun toByteArray(): ByteArray = out.toByteArray()
}

/** Minimal `postcard` decoder matching `srx_mobile` wire format. */
internal class SrxPostcardDecoder(private val bytes: ByteArray) {
    private var offset = 0

    fun readU8(): UByte {
        require(offset < bytes.size) { "unexpected EOF in postcard frame" }
        return bytes[offset++].toUByte()
    }

    fun readBool(): Boolean {
        val b = readU8().toInt()
        require(b <= 1) { "invalid boolean byte in postcard frame" }
        return b == 1
    }

    fun readVarint(): ULong {
        var result = 0UL
        var shift = 0
        repeat(10) {
            val b = readU8().toULong()
            result = result or ((b and 0x7FUL) shl shift)
            if ((b and 0x80UL) == 0UL) {
                return result
            }
            shift += 7
        }
        error("varint overflow in postcard frame")
    }

    fun readU16(): Int {
        val v = readVarint()
        require(v <= UShort.MAX_VALUE.toULong()) { "u16 overflow in postcard frame" }
        return v.toInt()
    }

    fun readU32(): UInt {
        val v = readVarint()
        require(v <= UInt.MAX_VALUE.toULong()) { "u32 overflow in postcard frame" }
        return v.toUInt()
    }

    fun readString(): String {
        val len = readVarint()
        require(len <= (bytes.size - offset).toULong()) { "string length overflow" }
        val count = len.toInt()
        val text = String(bytes, offset, count, Charsets.UTF_8)
        offset += count
        return text
    }

    fun readOptionalString(): String? = when (readU8().toInt()) {
        0 -> null
        1 -> readString()
        else -> error("invalid option tag in postcard frame")
    }

    fun readBytes(): ByteArray {
        val len = readVarint()
        require(len <= (bytes.size - offset).toULong()) { "byte slice length overflow" }
        val count = len.toInt()
        val out = bytes.copyOfRange(offset, offset + count)
        offset += count
        return out
    }

    fun readFixed16(): ByteArray {
        require(bytes.size - offset >= 16) { "unexpected EOF reading [u8; 16]" }
        val out = bytes.copyOfRange(offset, offset + 16)
        offset += 16
        return out
    }

    fun requireEnd() {
        require(offset == bytes.size) { "trailing bytes in postcard frame" }
    }
}

/** Orthogonal 3-mode UI spacing density (`0=Compact, 1=Normal, 2=Comfortable`). */
enum class SrxUiDensity(val wire: UByte, val label: String) {
    COMPACT(0u, "Compact"),
    NORMAL(1u, "Normal"),
    COMFORTABLE(2u, "Comfortable");

    companion object {
        fun fromWire(raw: Int): SrxUiDensity =
            entries.firstOrNull { it.wire.toInt() == raw } ?: NORMAL
    }
}

enum class SrxThemeGroupFilter(val label: String) {
    ALL("All"),
    TRINITY("Trinity"),
    COMMUNITY("Community"),
}

enum class SrxThemePolarityFilter(val label: String) {
    ALL("All"),
    DARK("Dark"),
    LIGHT("Light"),
    HC("HC"),
}

/** One theme catalog entry returned by `MobileRequest::ListThemes`. */
data class MobileThemeEntry(
    val slug: String,
    val displayName: String,
    val family: String,
    val group: String,
    val isDark: Boolean,
    val isHighContrast: Boolean,
    val swatchBgRgba: UInt,
    val swatchAccentRgba: UInt,
    val swatchFgRgba: UInt,
) {
    fun matches(
        query: String,
        groupFilter: SrxThemeGroupFilter,
        polarityFilter: SrxThemePolarityFilter,
    ): Boolean {
        when (groupFilter) {
            SrxThemeGroupFilter.ALL -> Unit
            SrxThemeGroupFilter.TRINITY -> if (!group.equals("trinity", ignoreCase = true)) return false
            SrxThemeGroupFilter.COMMUNITY -> if (!group.equals("community", ignoreCase = true)) return false
        }
        when (polarityFilter) {
            SrxThemePolarityFilter.ALL -> Unit
            SrxThemePolarityFilter.DARK -> if (!isDark) return false
            SrxThemePolarityFilter.LIGHT -> if (isDark) return false
            SrxThemePolarityFilter.HC -> if (!isHighContrast) return false
        }
        val q = query.trim().lowercase()
        if (q.isEmpty()) return true
        return displayName.lowercase().contains(q) ||
            slug.lowercase().contains(q) ||
            family.lowercase().contains(q) ||
            group.lowercase().contains(q)
    }

    internal companion object {
        fun decode(dec: SrxPostcardDecoder): MobileThemeEntry = MobileThemeEntry(
            slug = dec.readString(),
            displayName = dec.readString(),
            family = dec.readString(),
            group = dec.readString(),
            isDark = dec.readBool(),
            isHighContrast = dec.readBool(),
            swatchBgRgba = dec.readU32(),
            swatchAccentRgba = dec.readU32(),
            swatchFgRgba = dec.readU32(),
        )
    }
}

/** Resolved appearance snapshot returned over the frozen ABI-v1 bridge (`0xRRGGBBAA` colors). */
data class MobileAppearanceDto(
    val themeSlug: String,
    val isDark: Boolean,
    val cvdSafe: Boolean,
    val densityU8: Int,
    val densityCardPadPx: Int,
    val densitySectionGapPx: Int,
    val densityItemGapPx: Int,
    val densityRowHPx: Int,
    val touchTargetIosPt: Int,
    val touchTargetAndroidDp: Int,
    val tvTouchTargetPt: Int,
    val fidelityU8: Int,
    val clampReason: String?,
    val bgCanvasRgba: UInt,
    val bgElevatedRgba: UInt,
    val bgRecessedRgba: UInt,
    val fgPrimaryRgba: UInt,
    val fgMutedRgba: UInt,
    val borderDefaultRgba: UInt,
    val accentPrimaryRgba: UInt,
    val statusPassRgba: UInt,
    val statusWarnRgba: UInt,
    val statusFailRgba: UInt,
    val statusInfoRgba: UInt,
    val capsuleCedarBgRgba: UInt,
    val capsuleCedarFgRgba: UInt,
    val capsuleCedarBorderRgba: UInt,
    val capsuleTaintedBgRgba: UInt,
    val capsuleTaintedFgRgba: UInt,
    val capsuleTaintedBorderRgba: UInt,
    val capsuleTvBgRgba: UInt,
    val capsuleTvFgRgba: UInt,
    val capsuleTvBorderRgba: UInt,
) {
    val density: SrxUiDensity
        get() = SrxUiDensity.fromWire(densityU8)

    internal companion object {
        fun decode(dec: SrxPostcardDecoder): MobileAppearanceDto = MobileAppearanceDto(
            themeSlug = dec.readString(),
            isDark = dec.readBool(),
            cvdSafe = dec.readBool(),
            densityU8 = dec.readU8().toInt(),
            densityCardPadPx = dec.readU16(),
            densitySectionGapPx = dec.readU16(),
            densityItemGapPx = dec.readU16(),
            densityRowHPx = dec.readU16(),
            touchTargetIosPt = dec.readU16(),
            touchTargetAndroidDp = dec.readU16(),
            tvTouchTargetPt = dec.readU16(),
            fidelityU8 = dec.readU8().toInt(),
            clampReason = dec.readOptionalString(),
            bgCanvasRgba = dec.readU32(),
            bgElevatedRgba = dec.readU32(),
            bgRecessedRgba = dec.readU32(),
            fgPrimaryRgba = dec.readU32(),
            fgMutedRgba = dec.readU32(),
            borderDefaultRgba = dec.readU32(),
            accentPrimaryRgba = dec.readU32(),
            statusPassRgba = dec.readU32(),
            statusWarnRgba = dec.readU32(),
            statusFailRgba = dec.readU32(),
            statusInfoRgba = dec.readU32(),
            capsuleCedarBgRgba = dec.readU32(),
            capsuleCedarFgRgba = dec.readU32(),
            capsuleCedarBorderRgba = dec.readU32(),
            capsuleTaintedBgRgba = dec.readU32(),
            capsuleTaintedFgRgba = dec.readU32(),
            capsuleTaintedBorderRgba = dec.readU32(),
            capsuleTvBgRgba = dec.readU32(),
            capsuleTvFgRgba = dec.readU32(),
            capsuleTvBorderRgba = dec.readU32(),
        )
    }
}

private const val WIRE_REQ_SURFACE_INFO = 4UL
private const val WIRE_REQ_GET_APPEARANCE = 19UL
private const val WIRE_REQ_SET_APPEARANCE = 20UL
private const val WIRE_REQ_LIST_THEMES = 21UL

private const val WIRE_RESP_SURFACE_ACK = 4UL
private const val WIRE_RESP_APPEARANCE_SNAPSHOT = 16UL
private const val WIRE_RESP_THEME_CATALOG = 17UL

fun SrxMobileBridge.setSurface(tvKiosk: Boolean) {
    val payload = SrxPostcardEncoder()
        .writeVarint(WIRE_REQ_SURFACE_INFO)
        .writeU8(if (tvKiosk) 7u else 5u)
        .toByteArray()
    val dec = SrxPostcardDecoder(sendFrame(payload))
    require(dec.readVarint() == WIRE_RESP_SURFACE_ACK) { "unexpected SurfaceAck tag" }
    dec.readU8()
    dec.requireEnd()
}

fun SrxMobileBridge.getAppearance(): MobileAppearanceDto {
    val payload = SrxPostcardEncoder()
        .writeVarint(WIRE_REQ_GET_APPEARANCE)
        .toByteArray()
    val dec = SrxPostcardDecoder(sendFrame(payload))
    require(dec.readVarint() == WIRE_RESP_APPEARANCE_SNAPSHOT) { "unexpected AppearanceSnapshot tag" }
    val dto = MobileAppearanceDto.decode(dec)
    dec.requireEnd()
    return dto
}

fun SrxMobileBridge.setAppearance(
    themeSlug: String,
    cvdSafe: Boolean,
    density: SrxUiDensity,
    fidelityU8: UByte? = null,
): MobileAppearanceDto {
    val payload = SrxPostcardEncoder()
        .writeVarint(WIRE_REQ_SET_APPEARANCE)
        .writeString(themeSlug)
        .writeBool(cvdSafe)
        .writeU8(density.wire)
        .writeOptionalU8(fidelityU8)
        .toByteArray()
    val dec = SrxPostcardDecoder(sendFrame(payload))
    require(dec.readVarint() == WIRE_RESP_APPEARANCE_SNAPSHOT) { "unexpected AppearanceSnapshot tag" }
    val dto = MobileAppearanceDto.decode(dec)
    dec.requireEnd()
    return dto
}

fun SrxMobileBridge.listThemes(): List<MobileThemeEntry> {
    val payload = SrxPostcardEncoder()
        .writeVarint(WIRE_REQ_LIST_THEMES)
        .toByteArray()
    val dec = SrxPostcardDecoder(sendFrame(payload))
    require(dec.readVarint() == WIRE_RESP_THEME_CATALOG) { "unexpected ThemeCatalog tag" }
    val count = dec.readVarint()
    require(count <= 1_024UL) { "theme catalog exceeds bound" }
    val items = ArrayList<MobileThemeEntry>(count.toInt())
    repeat(count.toInt()) {
        items.add(MobileThemeEntry.decode(dec))
    }
    dec.requireEnd()
    return items
}
