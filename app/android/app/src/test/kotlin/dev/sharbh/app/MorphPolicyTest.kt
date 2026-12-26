package dev.sharbh.app

import dev.sharbh.app.theme.SrxMorphPolicy
import dev.sharbh.app.theme.SrxMorphProfile
import dev.sharbh.app.theme.SrxMorphSliderMode
import dev.sharbh.app.theme.SrxMorphTelemetry
import dev.sharbh.app.theme.SrxMorphThermalLevel
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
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
            assertFalse(intent.specularGlowEnabled)
            assertTrue(intent.animationsEnabled)
            assertTrue(intent.zone0OpaqueLocked)
        }

        val optical = SrxMorphPolicy.evaluate(
            mode = SrxMorphSliderMode.Fixed(SrxMorphProfile.F5),
            telemetry = SrxMorphTelemetry(refreshHz = 240),
        )
        assertEquals(SrxMorphProfile.F5, optical.profile)
        assertEquals(240, optical.targetRefreshHz)
        assertTrue(optical.glassBlurEnabled)
        assertTrue(optical.specularGlowEnabled)
        assertTrue(optical.animationsEnabled)
        assertTrue(optical.zone0OpaqueLocked)

        val fallback = SrxMorphPolicy.evaluate(
            mode = SrxMorphSliderMode.Auto,
            telemetry = SrxMorphTelemetry(refreshHz = 0),
        )
        assertEquals(SrxMorphProfile.F3, fallback.profile)
        assertEquals(60, fallback.targetRefreshHz)
        assertFalse(fallback.glassBlurEnabled)
        assertFalse(fallback.specularGlowEnabled)
        assertTrue(fallback.zone0OpaqueLocked)
    }

    @Test
    fun batterySaverAndThermalClampDownToF2() {
        val battery = SrxMorphPolicy.evaluate(
            mode = SrxMorphSliderMode.Fixed(SrxMorphProfile.F5),
            telemetry = SrxMorphTelemetry(refreshHz = 240, lowPowerMode = true),
        )
        assertEquals(SrxMorphProfile.F2, battery.profile)
        assertEquals(60, battery.targetRefreshHz)
        assertFalse(battery.glassBlurEnabled)
        assertFalse(battery.specularGlowEnabled)
        assertTrue(battery.zone0OpaqueLocked)

        val serious = SrxMorphPolicy.evaluate(
            mode = SrxMorphSliderMode.Fixed(SrxMorphProfile.F5),
            telemetry = SrxMorphTelemetry(refreshHz = 240, thermal = SrxMorphThermalLevel.SERIOUS),
        )
        assertEquals(SrxMorphProfile.F2, serious.profile)
        assertEquals(60, serious.targetRefreshHz)

        val critical = SrxMorphPolicy.evaluate(
            mode = SrxMorphSliderMode.Fixed(SrxMorphProfile.F5),
            telemetry = SrxMorphTelemetry(refreshHz = 240, thermal = SrxMorphThermalLevel.CRITICAL),
        )
        assertEquals(SrxMorphProfile.F2, critical.profile)
        assertEquals(30, critical.targetRefreshHz)

        val fair = SrxMorphPolicy.evaluate(
            mode = SrxMorphSliderMode.Fixed(SrxMorphProfile.F5),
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
            mode = SrxMorphSliderMode.Fixed(SrxMorphProfile.F5),
            telemetry = SrxMorphTelemetry(refreshHz = 240, reduceMotion = true),
        )
        assertEquals(SrxMorphProfile.F5, intent.profile)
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
            mode = SrxMorphSliderMode.Fixed(SrxMorphProfile.F5),
            telemetry = SrxMorphTelemetry(refreshHz = 120, tvKiosk = true),
        )
        assertEquals(SrxMorphProfile.F2, intent.profile)
        assertEquals(60, intent.targetRefreshHz)
        assertFalse(intent.glassBlurEnabled)
        assertFalse(intent.specularGlowEnabled)
        assertFalse(intent.animationsEnabled)
        assertEquals(8, intent.cardCornerRadiusDp)
        assertEquals(0, intent.cardElevationDp)
        assertTrue(intent.zone0OpaqueLocked)
    }

    @Test
    fun visualTokensScaleAcrossAllSixProfilesAndWireHelpers() {
        val expected = listOf(
            Triple(SrxMorphProfile.F0, 0, 0),
            Triple(SrxMorphProfile.F1, 4, 0),
            Triple(SrxMorphProfile.F2, 8, 0),
            Triple(SrxMorphProfile.F3, 12, 4),
            Triple(SrxMorphProfile.F4, 16, 8),
            Triple(SrxMorphProfile.F5, 20, 12),
        )
        assertEquals(7, SrxMorphSliderMode.allSteps.size)
        assertEquals(6, SrxMorphSliderMode.fixedSteps.size)
        assertEquals(0, SrxMorphSliderMode.Fixed(SrxMorphProfile.F0).levelPct)
        assertEquals(20, SrxMorphSliderMode.Fixed(SrxMorphProfile.F1).levelPct)
        assertEquals(40, SrxMorphSliderMode.Fixed(SrxMorphProfile.F2).levelPct)
        assertEquals(60, SrxMorphSliderMode.Fixed(SrxMorphProfile.F3).levelPct)
        assertEquals(80, SrxMorphSliderMode.Fixed(SrxMorphProfile.F4).levelPct)
        assertEquals(100, SrxMorphSliderMode.Fixed(SrxMorphProfile.F5).levelPct)
        for (byte in 0..5) {
            assertEquals(byte, SrxMorphProfile.fromWireByte(byte)?.rank)
        }
        assertNull(SrxMorphProfile.fromWireByte(6))
        assertEquals(SrxMorphProfile.F0, SrxMorphProfile.fromWireName("plain"))
        assertEquals(SrxMorphProfile.F0, SrxMorphProfile.fromWireName("terminal"))
        assertEquals(SrxMorphProfile.F1, SrxMorphProfile.fromWireName("solid"))
        assertEquals(SrxMorphProfile.F1, SrxMorphProfile.fromWireName("embedded"))
        assertEquals(SrxMorphProfile.F2, SrxMorphProfile.fromWireName("flat"))
        assertEquals(SrxMorphProfile.F3, SrxMorphProfile.fromWireName("balanced"))
        assertEquals(SrxMorphProfile.F4, SrxMorphProfile.fromWireName("layered"))
        assertEquals(SrxMorphProfile.F4, SrxMorphProfile.fromWireName("full"))
        assertEquals(SrxMorphProfile.F5, SrxMorphProfile.fromWireName("OPTICAL"))
        assertNull(SrxMorphProfile.fromWireName("ultra"))
        assertEquals(SrxMorphSliderMode.Auto, SrxMorphSliderMode.fromWireKey(null))
        assertEquals(SrxMorphSliderMode.Auto, SrxMorphSliderMode.fromWireKey("auto"))
        assertEquals(SrxMorphSliderMode.Auto, SrxMorphSliderMode.fromWireKey("invalid"))
        for (profile in SrxMorphProfile.entries) {
            val mode = SrxMorphSliderMode.Fixed(profile)
            assertEquals(mode, SrxMorphSliderMode.fromWireKey(mode.wireKey))
        }
        assertEquals(
            SrxMorphSliderMode.Fixed(SrxMorphProfile.F4),
            SrxMorphSliderMode.fromWireKey("full"),
        )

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
