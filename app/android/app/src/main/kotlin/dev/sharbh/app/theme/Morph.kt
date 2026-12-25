package dev.sharbh.app.theme

/** Canonical `F0`–`F4` adaptive fidelity profiles for Android companion surfaces. */
enum class SrxMorphProfile(
    val wireName: String,
    val rank: Int,
    val shortLabel: String,
    val displayName: String,
) {
    F0("terminal", 0, "F0", "F0 Terminal"),
    F1("embedded", 1, "F1", "F1 Embedded"),
    F2("flat", 2, "F2", "F2 Flat"),
    F3("balanced", 3, "F3", "F3 Balanced"),
    F4("full", 4, "F4", "F4 Full"),
}

/** Stepped Morph Level Slider selection (`Auto`, `F0`–`F4`). */
sealed class SrxMorphSliderMode(
    val id: String,
    val label: String,
    val shortLabel: String,
    val levelPct: Int,
) {
    data object Auto : SrxMorphSliderMode("auto", "Auto", "Auto", 100)

    data class Fixed(val profile: SrxMorphProfile) : SrxMorphSliderMode(
        id = profile.wireName,
        label = profile.displayName,
        shortLabel = profile.shortLabel,
        levelPct = when (profile) {
            SrxMorphProfile.F0 -> 0
            SrxMorphProfile.F1 -> 20
            SrxMorphProfile.F2 -> 40
            SrxMorphProfile.F3 -> 60
            SrxMorphProfile.F4 -> 100
        },
    )

    companion object {
        val allSteps: List<SrxMorphSliderMode> = listOf(
            Auto,
            Fixed(SrxMorphProfile.F0),
            Fixed(SrxMorphProfile.F1),
            Fixed(SrxMorphProfile.F2),
            Fixed(SrxMorphProfile.F3),
            Fixed(SrxMorphProfile.F4),
        )
    }
}

/** Host thermal state mapped from Android `PowerManager.THERMAL_STATUS_*` constants. */
enum class SrxMorphThermalLevel(val severity: Int) {
    NOMINAL(0),
    FAIR(1),
    SERIOUS(2),
    CRITICAL(3);

    companion object {
        fun fromAndroidThermalStatus(status: Int): SrxMorphThermalLevel = when {
            status < 0 -> FAIR
            status == 0 -> NOMINAL
            status <= 2 -> FAIR
            status == 3 -> SERIOUS
            else -> CRITICAL
        }
    }
}

/** Snapshot of Android display refresh, power, thermal, accessibility, and kiosk posture. */
data class SrxMorphTelemetry(
    val refreshHz: Int = 60,
    val lowPowerMode: Boolean = false,
    val thermal: SrxMorphThermalLevel = SrxMorphThermalLevel.NOMINAL,
    val reduceMotion: Boolean = false,
    val tvKiosk: Boolean = false,
) {
    val normalizedRefreshHz: Int
        get() = if (refreshHz > 0) refreshHz else 60
}

/** Resolved rendering intent produced by [SrxMorphPolicy]. */
data class SrxMorphEffectIntent(
    val profile: SrxMorphProfile,
    val targetRefreshHz: Int,
    val glassBlurEnabled: Boolean,
    val specularGlowEnabled: Boolean,
    val animationsEnabled: Boolean,
    val zone0OpaqueLocked: Boolean,
    val cardCornerRadiusDp: Int,
    val cardElevationDp: Int,
)

/** Pure-data adaptive fidelity evaluator with uncapped VRR above `120 Hz`. */
object SrxMorphPolicy {
    fun evaluate(
        mode: SrxMorphSliderMode,
        telemetry: SrxMorphTelemetry,
    ): SrxMorphEffectIntent {
        val hz = telemetry.normalizedRefreshHz
        if (telemetry.tvKiosk) {
            return SrxMorphEffectIntent(
                profile = SrxMorphProfile.F2,
                targetRefreshHz = minOf(hz, 60),
                glassBlurEnabled = false,
                specularGlowEnabled = false,
                animationsEnabled = false,
                zone0OpaqueLocked = true,
                cardCornerRadiusDp = 10,
                cardElevationDp = 0,
            )
        }

        val ceiling: SrxMorphProfile
        val maxRefreshHz: Int
        when {
            telemetry.thermal == SrxMorphThermalLevel.CRITICAL -> {
                ceiling = SrxMorphProfile.F2
                maxRefreshHz = minOf(hz, 30)
            }
            telemetry.lowPowerMode || telemetry.thermal.severity >= SrxMorphThermalLevel.SERIOUS.severity -> {
                ceiling = SrxMorphProfile.F2
                maxRefreshHz = minOf(hz, 60)
            }
            telemetry.thermal == SrxMorphThermalLevel.FAIR -> {
                ceiling = SrxMorphProfile.F3
                maxRefreshHz = hz
            }
            else -> {
                ceiling = SrxMorphProfile.F4
                maxRefreshHz = hz
            }
        }

        val requested = when (mode) {
            SrxMorphSliderMode.Auto -> if (hz >= 120) SrxMorphProfile.F4 else SrxMorphProfile.F3
            is SrxMorphSliderMode.Fixed -> mode.profile
        }

        val profile = if (requested.rank <= ceiling.rank) requested else ceiling
        val glass = profile.rank >= SrxMorphProfile.F3.rank &&
            !telemetry.lowPowerMode &&
            !telemetry.reduceMotion
        val glow = profile.rank >= SrxMorphProfile.F4.rank &&
            !telemetry.lowPowerMode &&
            !telemetry.reduceMotion
        val anim = profile.rank >= SrxMorphProfile.F2.rank && !telemetry.reduceMotion

        val cornerRadiusDp = when (profile) {
            SrxMorphProfile.F0 -> 0
            SrxMorphProfile.F1 -> 6
            SrxMorphProfile.F2 -> 10
            SrxMorphProfile.F3 -> 14
            SrxMorphProfile.F4 -> 18
        }

        val elevationDp = when {
            profile.rank >= SrxMorphProfile.F4.rank && !telemetry.reduceMotion -> 10
            profile.rank >= SrxMorphProfile.F3.rank -> 4
            else -> 0
        }

        return SrxMorphEffectIntent(
            profile = profile,
            targetRefreshHz = maxRefreshHz,
            glassBlurEnabled = glass,
            specularGlowEnabled = glow,
            animationsEnabled = anim,
            zone0OpaqueLocked = true,
            cardCornerRadiusDp = cornerRadiusDp,
            cardElevationDp = elevationDp,
        )
    }
}
