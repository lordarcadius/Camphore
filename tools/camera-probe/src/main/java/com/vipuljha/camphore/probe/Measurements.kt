package com.vipuljha.camphore.probe

import kotlin.math.abs
import kotlin.math.roundToInt
import kotlin.math.sqrt

/** Pixel brightness of a [size] x [size] square, row by row. */
class Luma(val size: Int, val pixels: FloatArray) {
    val mean: Double get() = pixels.average()
}

data class FrameTiming(val frames: Int, val fps: Double, val dropped: Int, val longestGapMs: Double)

/** Counts frames that are missing from a stream that should run at [targetFps]. */
fun frameTiming(timestampsNs: List<Long>, targetFps: Int = 30): FrameTiming {
    if (timestampsNs.size < 2) return FrameTiming(timestampsNs.size, fps = 0.0, dropped = 0, longestGapMs = 0.0)
    val interval = 1e9 / targetFps
    val gaps = timestampsNs.zipWithNext { a, b -> b - a }
    return FrameTiming(
        frames = timestampsNs.size,
        fps = gaps.size * 1e9 / (timestampsNs.last() - timestampsNs.first()),
        dropped = gaps.sumOf { ((it / interval).roundToInt() - 1).coerceAtLeast(0) },
        longestGapMs = gaps.max() / 1e6,
    )
}

/** The frame count matters too, because a stream that stops early shows no gap. */
fun isSustained(timing: FrameTiming, seconds: Int, minimumFps: Int = 29): Boolean =
    timing.dropped == 0 && timing.fps >= minimumFps && timing.frames >= minimumFps * seconds

fun List<Double>.median(): Double {
    val sorted = sorted()
    val middle = sorted.size / 2
    return if (sorted.size % 2 == 1) sorted[middle] else (sorted[middle - 1] + sorted[middle]) / 2
}

fun isClose(requested: Long, actual: Long?, tolerance: Double = 0.05): Boolean =
    actual != null && abs(actual - requested) <= requested * tolerance

/** Noise of one frame, from the change between frames that follow each other. */
fun temporalNoise(frames: List<Luma>): Double = frames.zipWithNext { a, b -> spreadOfDifference(a, b) / sqrt(2.0) }.average()

fun averageOf(frames: List<Luma>): Luma =
    Luma(frames[0].size, FloatArray(frames[0].pixels.size) { i -> (frames.sumOf { it.pixels[i].toDouble() } / frames.size).toFloat() })

/** Strength of edges: the mean absolute Laplacian. Use it on an average of frames, because noise raises it too. */
fun edgeEnergy(luma: Luma): Double {
    val n = luma.size
    val p = luma.pixels
    var sum = 0.0
    for (y in 1 until n - 1) {
        for (x in 1 until n - 1) {
            val i = y * n + x
            sum += abs(4 * p[i] - p[i - 1] - p[i + 1] - p[i - n] - p[i + n])
        }
    }
    return sum / ((n - 2) * (n - 2))
}

/** True if two averages of the same scene differ by more than [noise] can explain. */
fun sceneMoved(before: Luma, after: Luma, noise: Double): Boolean = spreadOfDifference(before, after) > 2 * noise.coerceAtLeast(0.5)

fun isClearlyHigher(a: Double, b: Double): Boolean = a >= b * 1.1 && a - b >= 0.05

private fun spreadOfDifference(a: Luma, b: Luma): Double {
    val differences = DoubleArray(a.pixels.size) { (b.pixels[it] - a.pixels[it]).toDouble() }
    val mean = differences.average()
    return sqrt(differences.sumOf { (it - mean) * (it - mean) } / differences.size)
}
