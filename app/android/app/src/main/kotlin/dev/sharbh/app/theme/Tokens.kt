package dev.sharbh.app.theme

import androidx.compose.material3.ColorScheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.ui.graphics.Color
import dev.sharbh.app.ffi.MobileAppearanceDto

/** Compiled Sharbh schema v2 theme identifiers matching `brand/generated/tokens.rs`. */
enum class SrxThemeId(val slug: String, val isDark: Boolean) {
    SHARBH_DARK("sharbh-dark", true),
    SHARBH_LIGHT("sharbh-light", false),
    PATRA_DARK("patra-dark", true),
    PATRA_LIGHT("patra-light", false),
    SANDHYA_DARK("sandhya-dark", true),
    SANDHYA_LIGHT("sandhya-light", false),
    SHUNYA_DARK("shunya-dark", true),
    SHUNYA_LIGHT("shunya-light", false),
    SUTRA_DARK("sutra-dark", true),
    SUTRA_LIGHT("sutra-light", false),
    ARANYA_DARK("aranya-dark", true),
    ARANYA_LIGHT("aranya-light", false),
    NALANDA_DARK("nalanda-dark", true),
    NALANDA_LIGHT("nalanda-light", false),
    YANTRA_DARK("yantra-dark", true),
    YANTRA_LIGHT("yantra-light", false),
    SHULNI_DARK("shulni-dark", true),
    SHULNI_LIGHT("shulni-light", false),
    PRANGRI_DARK("prangri-dark", true),
    PRANGRI_LIGHT("prangri-light", false),
    HC_DARK("hc-dark", true),
    HC_LIGHT("hc-light", false);

    companion object {
        fun fromSlug(raw: String): SrxThemeId {
            val normalized = raw.trim().lowercase()
            entries.firstOrNull { it.slug == normalized }?.let { return it }
            return when (normalized) {
                "dark", "sharbh" -> SHARBH_DARK
                "light" -> SHARBH_LIGHT
                "parchment" -> PATRA_LIGHT
                "patra" -> PATRA_DARK
                "twilight", "sandhya" -> SANDHYA_DARK
                "oled", "shunya" -> SHUNYA_DARK
                "sutra" -> SUTRA_DARK
                "aranya" -> ARANYA_DARK
                "nalanda" -> NALANDA_DARK
                "yantra" -> YANTRA_DARK
                "shulni" -> SHULNI_DARK
                "prangri" -> PRANGRI_DARK
                else -> SHARBH_DARK
            }
        }
    }
}

/** Converts a Rust-packed `0xRRGGBBAA` color into a Compose `Color`. */
fun rgbaToComposeColor(rgba: UInt): Color {
    val r = ((rgba shr 24) and 0xFFu).toInt()
    val g = ((rgba shr 16) and 0xFFu).toInt()
    val b = ((rgba shr 8) and 0xFFu).toInt()
    val a = (rgba and 0xFFu).toInt()
    return Color(r, g, b, a)
}

/** Zero-duplication palette adapter consuming Rust `MobileAppearanceDto` tokens. */
object SrxPalette {
    fun fromAppearance(dto: MobileAppearanceDto): ColorScheme {
        val primary = rgbaToComposeColor(dto.accentPrimaryRgba)
        val secondary = rgbaToComposeColor(dto.statusInfoRgba)
        val error = rgbaToComposeColor(dto.statusFailRgba)
        val background = rgbaToComposeColor(dto.bgCanvasRgba)
        val surface = rgbaToComposeColor(dto.bgElevatedRgba)
        val onBg = rgbaToComposeColor(dto.fgPrimaryRgba)
        val outline = rgbaToComposeColor(dto.borderDefaultRgba)
        return if (dto.isDark) {
            darkColorScheme(
                primary = primary,
                secondary = secondary,
                error = error,
                background = background,
                surface = surface,
                onBackground = onBg,
                onSurface = onBg,
                outline = outline,
            )
        } else {
            lightColorScheme(
                primary = primary,
                secondary = secondary,
                error = error,
                background = background,
                surface = surface,
                onBackground = onBg,
                onSurface = onBg,
                outline = outline,
            )
        }
    }

    /** Minimal polarity fallback used only when the native `srx_mobile` bridge is unavailable. */
    fun colorScheme(id: SrxThemeId, cvdSafe: Boolean = false): ColorScheme =
        if (id.isDark) darkColorScheme() else lightColorScheme()
}
