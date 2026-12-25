package dev.sharbh.app

import dev.sharbh.app.theme.SrxMorphPolicy
import dev.sharbh.app.theme.SrxMorphProfile
import dev.sharbh.app.theme.SrxMorphSliderMode
import dev.sharbh.app.theme.SrxMorphTelemetry
import dev.sharbh.app.theme.SrxMorphThermalLevel
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class MorphPolicyTest {
    @Test
    fun autoModeSelectsF4Above120HzAndPreservesUncappedVrr() {
        for (hz in listOf(120, 144, 240, 360, 480, 540)) {
            val intent = SrxMorphPolicy.evaluate(
                mode = SrxMorphSliderMode.Auto,
                telemetry = SrxMorphTelemetry(refreshHz = hz),
            )
            assertEquals(SrxMorphProfile.F4, intent.profile)
            assertEquals(hz, intent.targetRefreshHz)
            assertTrue(intent.glassBlurEnabled)
            assertTrue(intent.specularGlowEnabled)
            assertTrue(intent.animationsEnabled)
            assertTrue(intent.zone0OpaqueLocked)
        }

        val fallback = SrxMorphPolicy.evaluate(
            mode = SrxMorphSliderMode.Auto,
            telemetry = SrxMorphTelemetry(refreshHz = 0),
        )
        assertEquals(SrxMorphProfile.F3, fallback.profile)
        assertEquals(60, fallback.targetRefreshHz)
        assertTrue(fallback.glassBlurEnabled)
        assertFalse(fallback.specularGlowEnabled)
        assertTrue(fallback.zone0OpaqueLocked)
    }

    @Test
    fun batterySaverAndThermalClampDownToF2() {
        val battery = SrxMorphPolicy.evaluate(
            mode = SrxMorphSliderMode.Fixed(SrxMorphProfile.F4),
            telemetry = SrxMorphTelemetry(refreshHz = 240, lowPowerMode = true),
        )
        assertEquals(SrxMorphProfile.F2, battery.profile)
        assertEquals(60, battery.targetRefreshHz)
        assertFalse(battery.glassBlurEnabled)
        assertFalse(battery.specularGlowEnabled)
        assertTrue(battery.zone0OpaqueLocked)

        val serious = SrxMorphPolicy.evaluate(
            mode = SrxMorphSliderMode.Auto,
            telemetry = SrxMorphTelemetry(refreshHz = 240, thermal = SrxMorphThermalLevel.SERIOUS),
        )
        assertEquals(SrxMorphProfile.F2, serious.profile)
        assertEquals(60, serious.targetRefreshHz)

        val critical = SrxMorphPolicy.evaluate(
            mode = SrxMorphSliderMode.Auto,
            telemetry = SrxMorphTelemetry(refreshHz = 240, thermal = SrxMorphThermalLevel.CRITICAL),
        )
        assertEquals(SrxMorphProfile.F2, critical.profile)
        assertEquals(30, critical.targetRefreshHz)

        val fair = SrxMorphPolicy.evaluate(
            mode = SrxMorphSliderMode.Auto,
            telemetry = SrxMorphTelemetry(refreshHz = 240, thermal = SrxMorphThermalLevel.FAIR),
        )
        assertEquals(SrxMorphProfile.F3, fair.profile)
        assertEquals(240, fair.targetRefreshHz)

        assertEquals(SrxMorphThermalLevel.FAIR, SrxMorphThermalLevel.fromAndroidThermalStatus(-1))
        assertEquals(SrxMorphThermalLevel.NOMINAL, SrxMorphThermalLevel.fromAndroidThermalStatus(0))
        assertEquals(SrxMorphThermalLevel.FAIR, SrxMorphThermalLevel.fromAndroidThermalStatus(1))
        assertEquals(SrxMorphThermalLevel.FAIR, SrxMorphThermalLevel.fromAndroidThermalStatus(2))
        assertEquals(SrxMorphThermalLevel.SERIOUS, SrxMorphThermalLevel.fromAndroidThermalStatus(3))
        assertEquals(SrxMorphThermalLevel.CRITICAL, SrxMorphThermalLevel.fromAndroidThermalStatus(4))
        assertEquals(SrxMorphThermalLevel.CRITICAL, SrxMorphThermalLevel.fromAndroidThermalStatus(6))
    }

    @Test
    fun reduceMotionDisablesAnimationsGlassAndGlow() {
        val intent = SrxMorphPolicy.evaluate(
            mode = SrxMorphSliderMode.Fixed(SrxMorphProfile.F4),
            telemetry = SrxMorphTelemetry(refreshHz = 240, reduceMotion = true),
        )
        assertEquals(SrxMorphProfile.F4, intent.profile)
        assertEquals(240, intent.targetRefreshHz)
        assertFalse(intent.animationsEnabled)
        assertFalse(intent.glassBlurEnabled)
        assertFalse(intent.specularGlowEnabled)
        assertEquals(4, intent.cardElevationDp)
        assertTrue(intent.zone0OpaqueLocked)
    }

    @Test
    fun tvKioskLocksToReadOnlyF2AndZone0Opaque() {
        val intent = SrxMorphPolicy.evaluate(
            mode = SrxMorphSliderMode.Fixed(SrxMorphProfile.F4),
            telemetry = SrxMorphTelemetry(refreshHz = 120, tvKiosk = true),
        )
        assertEquals(SrxMorphProfile.F2, intent.profile)
        assertEquals(60, intent.targetRefreshHz)
        assertFalse(intent.glassBlurEnabled)
        assertFalse(intent.specularGlowEnabled)
        assertFalse(intent.animationsEnabled)
        assertEquals(10, intent.cardCornerRadiusDp)
        assertEquals(0, intent.cardElevationDp)
        assertTrue(intent.zone0OpaqueLocked)
    }

    @Test
    fun visualTokensScaleAcrossAllFiveProfilesAndLockZoneZero() {
        val expected = listOf(
            Triple(SrxMorphProfile.F0, 0, 0),
            Triple(SrxMorphProfile.F1, 6, 0),
            Triple(SrxMorphProfile.F2, 10, 0),
            Triple(SrxMorphProfile.F3, 14, 4),
            Triple(SrxMorphProfile.F4, 18, 10),
        )
        assertEquals(6, SrxMorphSliderMode.allSteps.size)
        for ((profile, radiusDp, elevationDp) in expected) {
            val intent = SrxMorphPolicy.evaluate(
                mode = SrxMorphSliderMode.Fixed(profile),
                telemetry = SrxMorphTelemetry(refreshHz = 240),
            )
            assertEquals(profile, intent.profile)
            assertEquals(radiusDp, intent.cardCornerRadiusDp)
            assertEquals(elevationDp, intent.cardElevationDp)
            assertTrue(intent.zone0OpaqueLocked)
        }
    }
}
