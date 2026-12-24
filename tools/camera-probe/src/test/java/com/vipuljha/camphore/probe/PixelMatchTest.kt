package com.vipuljha.camphore.probe

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.random.Random

class PixelMatchTest {
    private val points = samplePoints(WIDTH, HEIGHT)
    private val noise = Random(1).let { random -> List(WIDTH * HEIGHT) { random.nextInt(-9, 10) } }

    /** A smooth picture with noise, as 10-bit RAW. */
    private fun pixel(x: Int, y: Int) = 100 + 600 * x / WIDTH + 200 * y / HEIGHT + noise[y * WIDTH + x]

    /** Compares the picture with what the GPU [read]. The driver gives that in the green channel, on a scale of its own. */
    private fun match(picture: (x: Int, y: Int) -> Int = ::pixel, read: (x: Int, y: Int) -> Int): PixelMatch {
        val cpu = IntArray(points.size) { picture(points[it].first, points[it].second) }
        val neighbors = IntArray(points.size) { picture((points[it].first + 2).coerceAtMost(WIDTH - 1), points[it].second) }
        val gpu = FloatArray(points.size * 4)
        points.forEachIndexed { i, (x, y) -> gpu[i * 4 + 1] = read(x, y) / 65535f }
        return matchPixels(gpu, cpu, neighbors)
    }

    private fun outcome(picture: (x: Int, y: Int) -> Int = ::pixel, read: (x: Int, y: Int) -> Int): Outcome =
        importVerdict(match(picture, read)).first

    @Test
    fun thePointsCoverTheFrameAndEveryColorOfTheRawPattern() {
        assertTrue(points.all { (x, y) -> x in 0 until WIDTH && y in 0 until HEIGHT })
        assertTrue((0 to 0) in points && (WIDTH - 1 to HEIGHT - 1) in points)
        assertEquals(4, points.map { (x, y) -> x % 2 to y % 2 }.distinct().size)
    }

    @Test
    fun theSamePixelsMatchInAnyChannelAndScale() {
        assertEquals(Outcome.PASS, outcome(read = ::pixel))
        assertEquals(1, match(read = ::pixel).channel)
    }

    @Test
    fun aShiftedPictureDoesNotMatch() {
        assertEquals(Outcome.FAIL, outcome { x, y -> pixel((x + 1).coerceAtMost(WIDTH - 1), y) })
        assertEquals(Outcome.FAIL, outcome { x, y -> pixel(x, (y + 2).coerceAtMost(HEIGHT - 1)) })
    }

    @Test
    fun rawCutToEightBitsDoesNotMatch() {
        assertEquals(Outcome.FAIL, outcome { x, y -> pixel(x, y) / 4 * 4 })
    }

    @Test
    fun aBlackPictureFromTheGpuDoesNotMatch() {
        assertEquals(Outcome.FAIL, outcome { _, _ -> 0 })
    }

    /** Two flat areas have contrast, but a shift changes almost no point. */
    @Test
    fun aFlatPictureProvesNothing() {
        fun halves(x: Int, y: Int) = if (x < WIDTH / 2) 64 else 900
        assertEquals(Outcome.INCONCLUSIVE, outcome(::halves, ::halves))
        assertEquals(Outcome.INCONCLUSIVE, outcome({ _, _ -> 64 }) { _, _ -> 64 })
    }

    private companion object {
        const val WIDTH = 640
        const val HEIGHT = 480
    }
}
