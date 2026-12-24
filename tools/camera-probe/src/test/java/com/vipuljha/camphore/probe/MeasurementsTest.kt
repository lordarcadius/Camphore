package com.vipuljha.camphore.probe

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.util.Random

class MeasurementsTest {
    private val random = Random(1)

    /** Vertical stripes of 8 pixels, with [noise] added and the edges raised by [sharpening]. */
    private fun frame(noise: Double, sharpening: Float = 0f, shift: Int = 0): Luma {
        val size = 64
        return Luma(
            size,
            FloatArray(size * size) {
                val x = it % size + shift
                val edge = if (x % 8 == 0) sharpening else 0f
                (if (x / 8 % 2 == 0) 60f else 120f) + edge + (random.nextGaussian() * noise).toFloat()
            },
        )
    }

    private fun frames(noise: Double, sharpening: Float = 0f, shift: Int = 0) = List(8) { frame(noise, sharpening, shift) }

    @Test
    fun aSteadyStreamHasNoDroppedFrames() {
        val timing = frameTiming(List(31) { it * 33_333_333L })
        assertEquals(31, timing.frames)
        assertEquals(30.0, timing.fps, 0.01)
        assertEquals(0, timing.dropped)
    }

    @Test
    fun missingFramesAreCounted() {
        val timestamps = (List(10) { it } + List(10) { it + 12 }).map { it * 33_333_333L }
        val timing = frameTiming(timestamps)
        assertEquals(2, timing.dropped)
        assertEquals(100.0, timing.longestGapMs, 0.1)
    }

    @Test
    fun aStreamAtHalfSpeedDropsEveryOtherFrame() {
        assertEquals(10, frameTiming(List(11) { it * 66_666_666L }).dropped)
    }

    @Test
    fun aStreamThatStopsEarlyIsNotSustained() {
        val tenSeconds = frameTiming(List(300) { it * 33_333_333L })
        assertTrue(isSustained(tenSeconds, seconds = 10))
        assertFalse(isSustained(tenSeconds, seconds = 300))
    }

    @Test
    fun oneDroppedFrameIsNotSustained() {
        assertFalse(isSustained(frameTiming((List(150) { it } + List(150) { it + 151 }).map { it * 33_333_333L }), seconds = 10))
    }

    @Test
    fun tooFewFramesGiveNoFrameRate() {
        assertEquals(FrameTiming(1, 0.0, 0, 0.0), frameTiming(listOf(5L)))
    }

    @Test
    fun medianIgnoresOneOutlier() {
        assertEquals(2.0, listOf(1.0, 100.0, 2.0).median(), 0.0)
        assertEquals(1.5, listOf(1.0, 2.0).median(), 0.0)
    }

    @Test
    fun aValueIsCloseWithinFivePercent() {
        assertTrue(isClose(10_000, 10_500))
        assertFalse(isClose(10_000, 10_501))
        assertFalse(isClose(10_000, null))
    }

    @Test
    fun temporalNoiseMeasuresTheNoiseThatWasAdded() {
        assertEquals(3.0, temporalNoise(frames(noise = 3.0)), 0.2)
        assertEquals(0.0, temporalNoise(frames(noise = 0.0)), 0.0)
    }

    @Test
    fun edgeEnergyRisesWithSharpeningAndHardlyWithNoise() {
        val plain = edgeEnergy(averageOf(frames(noise = 0.0)))
        assertTrue(isClearlyHigher(edgeEnergy(averageOf(frames(noise = 0.0, sharpening = 20f))), plain))
        assertFalse(isClearlyHigher(edgeEnergy(averageOf(frames(noise = 1.0))), plain))
    }

    @Test
    fun aMovedSceneIsNoticed() {
        val before = averageOf(frames(noise = 2.0))
        assertFalse(sceneMoved(before, averageOf(frames(noise = 2.0)), noise = 2.0))
        assertTrue(sceneMoved(before, averageOf(frames(noise = 2.0, shift = 4)), noise = 2.0))
    }
}
