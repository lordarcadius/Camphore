package com.vipuljha.camphore.probe

import com.vipuljha.camphore.camera.CameraReport
import com.vipuljha.camphore.camera.CapabilityReport
import com.vipuljha.camphore.camera.StreamFormat
import com.vipuljha.camphore.camera.StreamSize
import kotlin.math.abs
import kotlin.math.hypot

enum class Lens { ULTRAWIDE, MAIN, TELEPHOTO }

/** A way to reach a camera: open [openId], and ask it for the frames of [physicalId] if that is set. */
data class Route(val openId: String, val physicalId: String?)

private const val FULL_FRAME_DIAGONAL_MM = 43.27
private const val MAX_BINNED_PIXELS = 20_000_000L

/**
 * The rear lens an app gets when it opens this camera at zoom ratio 1. `null` for a front camera.
 * - For a camera with one lens it comes from the 35 mm equivalent.
 * - A logical camera counts as the main lens, because it starts there.
 */
val CameraReport.lens: Lens?
    get() {
        val details = details ?: return null
        if (details.facing != "BACK") return null
        if (details.physicalIds.isNotEmpty()) return Lens.MAIN
        val focalLength = details.lens.focalLengthsMm?.firstOrNull() ?: return null
        val size = details.sensor.physicalSizeMm ?: return null
        val diagonal = hypot((size.width ?: return null).toDouble(), (size.height ?: return null).toDouble())
        val equivalent = focalLength * FULL_FRAME_DIAGONAL_MM / diagonal
        return when {
            equivalent < 20 -> Lens.ULTRAWIDE
            equivalent <= 50 -> Lens.MAIN
            else -> Lens.TELEPHOTO
        }
    }

/** Every way to reach camera [id], the one most likely to work first. */
fun CapabilityReport.routesTo(id: String): List<Route> {
    val direct = Route(openId = id, physicalId = null)
    val throughLogical = cameras
        .filter { it.listed && id in it.details?.physicalIds.orEmpty() }
        .map { Route(openId = it.id, physicalId = id) }
    val listed = cameras.any { it.id == id && it.listed }
    return if (listed) listOf(direct) + throughLogical else throughLogical + direct
}

/**
 * True if the metadata shows that the frames come from the camera this route asks for.
 * A physical stream without metadata of its own proves nothing, because the frames can come from another lens.
 */
fun isLensConfirmed(route: Route, focalLength: Float?, focalLengthsOfCamera: List<Float?>): Boolean =
    if (focalLength == null) {
        route.physicalId == null
    } else {
        focalLengthsOfCamera.any { it != null && abs(it - focalLength) < 0.05f }
    }

val StreamSize.pixels: Long get() = width.toLong() * height

fun List<StreamFormat>?.sizesOf(format: String): List<StreamSize> =
    orEmpty().filter { it.format == format }.flatMap { it.sizes + it.highResolutionSizes.orEmpty() }

/** The largest size of at most 1920 x 1080. */
fun List<StreamSize>.previewSize(): StreamSize? =
    filter { it.width <= 1920 && it.height <= 1080 }.maxByOrNull { it.pixels }

fun List<StreamSize>.analysisSize(): StreamSize? = minByOrNull { abs(it.width - 640) }

/** The RAW size of the normal, binned sensor mode. */
fun List<StreamSize>.binnedSize(): StreamSize? =
    filter { it.pixels <= MAX_BINNED_PIXELS }.maxByOrNull { it.pixels } ?: minByOrNull { it.pixels }

fun zoomSteps(min: Float, max: Float, count: Int = 10): List<Float> =
    List(count) { (min * Math.pow((max / min).toDouble(), it / (count - 1.0))).toFloat().coerceIn(min, max) }

/**
 * The best result for each lens, because it is enough if one camera ID reaches it.
 * A FAIL next to an ERROR stays open, because the camera that broke could have passed.
 */
fun bestPerLens(results: List<Pair<Lens, Pair<Outcome, String>>>): Map<Lens, Pair<Outcome, String>> =
    results.groupBy({ it.first }, { it.second }).mapValues { (_, outcomes) ->
        val best = outcomes.minBy { it.first }
        if (best.first == Outcome.FAIL) outcomes.maxBy { it.first } else best
    }

/**
 * Answers A2 for one camera.
 * - A wide range alone is not enough, because it can be a digital crop of one lens.
 * - The lens comes from the active physical camera, or from the focal length if the phone does not report that camera.
 */
fun zoomVerdict(min: Float, max: Float, lensesSeen: Set<Lens>, focalLengthsSeen: Set<Float>): Pair<Outcome, String> {
    val range = "The range is $min to $max"
    return when {
        min > 0.7f || max < 6f -> Outcome.FAIL to "$range. It has to cover 0.7 to 6."
        lensesSeen.containsAll(Lens.entries) || focalLengthsSeen.size >= Lens.entries.size ->
            Outcome.PASS to "$range, and the zoom reaches three lenses."
        else -> Outcome.INCONCLUSIVE to "$range, but the sweep did not show three lenses. " +
            "Seen: $lensesSeen, focal lengths $focalLengthsSeen. A close or dark scene can cause this."
    }
}
