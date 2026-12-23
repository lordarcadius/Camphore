package com.vipuljha.camphore.probe

import kotlin.math.abs

/**
 * How well the values of the GPU fit the values of the CPU, in steps of the CPU values.
 * - [share] is the part of the points that are at most one step off, from 0 to 1.
 * - [detail] is the part of the points whose neighbor is more than one step away. In a flat picture wrong pixels fit too.
 */
data class PixelMatch(val channel: Int, val share: Double, val worst: Double, val detail: Double)

private const val POINTS_PER_SIDE = 32
private const val ONE_STEP = 1.0
private const val MINIMUM_DETAIL = 0.1
private const val MINIMUM_SHARE = 0.99

/** A grid over the whole frame, up to the last row and column. It has even and odd places, so it meets every color of a RAW pattern. */
fun samplePoints(width: Int, height: Int): List<Pair<Int, Int>> {
    fun places(size: Int) = List(POINTS_PER_SIDE) { i -> (size - 2) * i / (POINTS_PER_SIDE - 1) / 2 * 2 + i % 2 }
    return places(height).flatMap { y -> places(width).map { x -> x to y } }
}

/**
 * Compares four [gpu] values for each point with the one [cpu] value. [neighbors] are CPU values close to the points.
 * The driver chooses the channel, scale and offset, so this fits a line for each channel and takes the best.
 */
fun matchPixels(gpu: FloatArray, cpu: IntArray, neighbors: IntArray): PixelMatch {
    val mean = cpu.average()
    val detail = cpu.indices.count { abs(cpu[it] - neighbors[it]) > ONE_STEP }.toDouble() / cpu.size
    return (0..3).map { channel ->
        val values = DoubleArray(cpu.size) { gpu[it * 4 + channel].toDouble() }
        val valuesMean = values.average()
        val spread = values.sumOf { (it - valuesMean) * (it - valuesMean) }
        val slope = if (spread == 0.0) 0.0 else values.indices.sumOf { (values[it] - valuesMean) * (cpu[it] - mean) } / spread
        val errors = values.indices.map { abs(mean + slope * (values[it] - valuesMean) - cpu[it]) }
        PixelMatch(channel, share = errors.count { it <= ONE_STEP }.toDouble() / cpu.size, worst = errors.max(), detail = detail)
    }.maxBy { it.share }
}

fun importVerdict(match: PixelMatch): Pair<Outcome, String> = when {
    match.detail < MINIMUM_DETAIL -> Outcome.INCONCLUSIVE to "imported, but the picture has too little detail to compare it"
    match.share < MINIMUM_SHARE -> Outcome.FAIL to "imported, but the GPU reads other pixels than the CPU"
    else -> Outcome.PASS to "imported"
}
