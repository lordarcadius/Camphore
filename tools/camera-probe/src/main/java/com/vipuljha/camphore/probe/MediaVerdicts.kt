package com.vipuljha.camphore.probe

import com.vipuljha.camphore.camera.StreamSize
import java.util.Locale

/** One step of 8 bits in steps of 10 bits. */
private const val EIGHT_BIT_STEP = 4.0
private const val MINIMUM_FPS = 29
private const val MAX_30_FPS_DURATION_NS = 33_400_000L

/**
 * Answers A10. It needs an Ultra HDR JPEG, one of the 10-bit formats and a display that shows HDR.
 * The reason names every part, because each has its own fallback in the PRD.
 */
fun stillVerdict(
    ultraHdr: Pair<Outcome, String>,
    tenBit: Map<String, Pair<Outcome, String>>,
    display: Pair<Outcome, String>,
): Pair<Outcome, String> {
    val parts = mapOf("Ultra HDR JPEG" to ultraHdr) + tenBit + ("Display" to display)
    return listOf(ultraHdr, tenBit.values.best(), display).maxOf { it.first } to
        parts.map { (name, result) -> "$name: ${result.second}." }.joinToString(" ")
}

/** Android can open a right HLG file in another color space. Then the file is good, but it is not known who shows it as HDR. */
fun tenBitVerdict(isTenBit: Boolean, rampError: Double, opensAsHlg: Boolean): Pair<Outcome, String> = when {
    !isTenBit -> Outcome.FAIL to "encoded, but Android opens it with 8 bits"
    rampError > EIGHT_BIT_STEP -> Outcome.FAIL to "encoded, but the picture changed"
    !opensAsHlg -> Outcome.INCONCLUSIVE to "a good 10-bit file, but Android does not open it as HLG"
    else -> Outcome.PASS to "valid"
}

/** The display follows the window and not the picture, so this says nothing about a single file. */
fun displayVerdict(isRatioReported: Boolean, highestRatio: Float): Pair<Outcome, String> = when {
    !isRatioReported -> Outcome.INCONCLUSIVE to "HDR, but it does not report how much brighter it gets"
    highestRatio <= 1.01f -> Outcome.INCONCLUSIVE to "HDR, but it did not get brighter. Battery saver can cause this"
    else -> Outcome.PASS to "gets $highestRatio times brighter for HDR"
}

/** Sizes of 16:9 from 720p to 4K that the camera gives at 30 fps, the largest first. */
fun List<StreamSize>.videoSizes(): List<StreamSize> =
    filter { it.width * 9 == it.height * 16 && it.width in 1280..3840 && it.minFrameDurationNs <= MAX_30_FPS_DURATION_NS }
        .sortedByDescending { it.pixels }

/**
 * Judges one recording. [isHlg] and [isTenBit] are `null` if the file does not say.
 * - PRD 14 asks for HEVC, so a recording with another codec does not pass.
 * - The number of frames matters too, because a recording that stops early can have the right speed.
 */
fun hlgVerdict(
    codec: TenBitCodec,
    size: String,
    timing: FrameTiming,
    seconds: Int,
    isHlg: Boolean?,
    isTenBit: Boolean?,
): Pair<Outcome, String> {
    val recording = "%s %s at %.1f fps".format(Locale.ROOT, codec, size, timing.fps)
    return when {
        isHlg == false || isTenBit == false -> Outcome.FAIL to "$recording is not 10-bit HLG"
        timing.frames < MINIMUM_FPS * seconds -> Outcome.FAIL to "$recording gave only ${timing.frames} frames in $seconds seconds"
        timing.fps < MINIMUM_FPS -> Outcome.FAIL to "$recording is too slow"
        codec != TenBitCodec.HEVC -> Outcome.FAIL to "HLG works with $recording, but not with HEVC"
        isHlg == null || isTenBit == null -> Outcome.INCONCLUSIVE to "$recording works, but the file does not say that it is 10-bit HLG"
        else -> Outcome.PASS to "HLG with $recording"
    }
}

/** Answers A11 for one camera. One working stabilization mode is enough. */
fun videoVerdict(hlg: Pair<Outcome, String>, stabilization: Map<String, Pair<Outcome, String>>): Pair<Outcome, String> {
    val best = stabilization.values.ifEmpty { listOf(Outcome.FAIL to "") }.best()
    val working = stabilization.filterValues { it.first == Outcome.PASS }.keys
    return maxOf(hlg.first, best.first) to "${hlg.second}, video stabilization: ${working.ifEmpty { "none" }}"
}
