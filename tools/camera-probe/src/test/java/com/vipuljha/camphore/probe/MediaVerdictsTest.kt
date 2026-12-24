package com.vipuljha.camphore.probe

import com.vipuljha.camphore.camera.StreamSize
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class MediaVerdictsTest {
    private val pass = Outcome.PASS to "valid"
    private val fail = Outcome.FAIL to "refused"
    private val error = Outcome.ERROR to "broke"
    private val inconclusive = Outcome.INCONCLUSIVE to "not reported"

    private fun stills(
        ultraHdr: Pair<Outcome, String> = pass,
        heic: Pair<Outcome, String> = pass,
        avif: Pair<Outcome, String> = pass,
        display: Pair<Outcome, String> = pass,
    ) = stillVerdict(ultraHdr, mapOf("10-bit HEIC" to heic, "10-bit AVIF" to avif), display)

    @Test
    fun oneTenBitFormatIsEnough() {
        assertEquals(Outcome.PASS, stills(heic = fail).first)
        assertEquals(Outcome.PASS, stills(avif = error).first)
        assertEquals(Outcome.FAIL, stills(heic = fail, avif = fail).first)
        assertEquals(Outcome.ERROR, stills(heic = error, avif = fail).first)
    }

    @Test
    fun stillsNeedUltraHdrAndAnHdrDisplay() {
        assertEquals(Outcome.FAIL, stills(ultraHdr = fail).first)
        assertEquals(Outcome.FAIL, stills(display = fail).first)
        assertEquals(Outcome.INCONCLUSIVE, stills(display = inconclusive).first)
    }

    @Test
    fun theReasonNamesEveryFormat() {
        assertEquals(
            "Ultra HDR JPEG: valid. 10-bit HEIC: refused. 10-bit AVIF: valid. Display: valid.",
            stills(heic = fail).second,
        )
    }

    @Test
    fun aTenBitStillComesBackAsItWasDrawn() {
        fun outcome(isTenBit: Boolean = true, rampError: Double = 0.7, opensAsHlg: Boolean = true) =
            tenBitVerdict(isTenBit, rampError, opensAsHlg).first
        assertEquals(Outcome.PASS, outcome())
        assertEquals(Outcome.FAIL, outcome(isTenBit = false))
        assertEquals(Outcome.FAIL, outcome(rampError = 40.0))
        assertEquals(Outcome.INCONCLUSIVE, outcome(opensAsHlg = false))
    }

    @Test
    fun aDisplayThatDoesNotGetBrighterProvesNothing() {
        assertEquals(Outcome.PASS, displayVerdict(isRatioReported = true, highestRatio = 3f).first)
        assertEquals(Outcome.INCONCLUSIVE, displayVerdict(isRatioReported = true, highestRatio = 1f).first)
        assertEquals(Outcome.INCONCLUSIVE, displayVerdict(isRatioReported = false, highestRatio = 1f).first)
    }

    @Test
    fun videoSizesAreWideAndFastEnough() {
        fun size(width: Int, height: Int, fps: Int) = StreamSize(width, height, 1_000_000_000L / fps, stallDurationNs = 0)
        val sizes =
            listOf(
                size(640, 360, 30),
                size(1280, 720, 60),
                size(4000, 3000, 30),
                size(3840, 2160, 30),
                size(7680, 4320, 30),
                size(1920, 1080, 24),
            )
        assertEquals(listOf(3840, 1280), sizes.videoSizes().map { it.width })
    }

    private fun hlg(
        codec: TenBitCodec = TenBitCodec.HEVC,
        frames: Int = 150,
        fps: Double = 30.0,
        isHlg: Boolean? = true,
        isTenBit: Boolean? = true,
    ) = hlgVerdict(codec, "3840x2160", FrameTiming(frames, fps, dropped = 0, longestGapMs = 34.0), 5, isHlg, isTenBit).first

    @Test
    fun onlyHevcAtFullSpeedPassesAsHlg() {
        assertEquals(Outcome.PASS, hlg())
        assertEquals(Outcome.FAIL, hlg(codec = TenBitCodec.AV1))
        assertEquals(Outcome.FAIL, hlg(frames = 120, fps = 24.0))
        assertEquals(Outcome.FAIL, hlg(isHlg = false))
        assertEquals(Outcome.FAIL, hlg(isTenBit = false))
    }

    @Test
    fun aRecordingThatStopsEarlyFails() {
        assertEquals(Outcome.FAIL, hlg(frames = 60))
        assertEquals(Outcome.FAIL, hlg(frames = 0, fps = 0.0))
    }

    @Test
    fun aFileThatDoesNotNameItsFormatProvesNothing() {
        assertEquals(Outcome.INCONCLUSIVE, hlg(isHlg = null))
        assertEquals(Outcome.INCONCLUSIVE, hlg(isTenBit = null))
        assertEquals(Outcome.FAIL, hlg(isHlg = null, isTenBit = false))
    }

    @Test
    fun videoNeedsHlgAndOneStabilizationMode() {
        assertEquals(Outcome.PASS, videoVerdict(pass, mapOf("ON" to fail, "PREVIEW_STABILIZATION" to pass)).first)
        assertEquals(Outcome.FAIL, videoVerdict(pass, emptyMap()).first)
        assertEquals(Outcome.FAIL, videoVerdict(fail, mapOf("ON" to pass)).first)
        assertEquals(Outcome.ERROR, videoVerdict(pass, mapOf("ON" to error)).first)
        assertTrue("[ON]" in videoVerdict(fail, mapOf("ON" to pass)).second)
    }
}
