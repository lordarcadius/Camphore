package com.vipuljha.camphore.probe

import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.graphics.Bitmap
import android.graphics.ColorSpace
import android.graphics.ImageFormat
import android.hardware.HardwareBuffer
import android.hardware.camera2.CameraCharacteristics
import android.hardware.camera2.CameraDevice
import android.hardware.camera2.CameraManager
import android.hardware.camera2.CameraMetadata
import android.hardware.camera2.CaptureRequest
import android.hardware.camera2.CaptureResult
import android.media.Image
import android.media.MediaCodecInfo
import android.media.MediaCodecInfo.CodecCapabilities
import android.media.MediaFormat
import android.os.BatteryManager
import android.os.PowerManager
import android.util.Range
import com.vipuljha.camphore.camera.CameraReport
import com.vipuljha.camphore.camera.CapabilityReport
import com.vipuljha.camphore.camera.StreamSize
import com.vipuljha.camphore.camera.readCamera
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonArrayBuilder
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.addJsonObject
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray
import kotlinx.serialization.json.putJsonObject
import java.io.File
import java.util.Locale
import java.util.concurrent.CompletableFuture
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import kotlin.math.abs
import kotlin.math.min

/**
 * The tests for assumptions A1 to A11 and A13 (PRD 5.1) and the session checks (PRD 7.1).
 * - They measure every camera, but the outcome looks at the rear lenses only.
 * - A camera that refuses to open or to stream is written into the data, and the test goes on with the next one.
 */
class StreamTests(
    private val context: Context,
    private val report: CapabilityReport,
    private val rig: CameraRig,
    private val ringSeconds: Int,
    private val showHdr: (Bitmap) -> Float,
) {
    private class Test(val id: String, val question: String, val run: () -> Verdict)

    private val cameras = report.cameras.filter { it.details != null }

    private val tests = listOf(
        Test("A1", "Can this app get frames from each rear lens?", ::lensAccess),
        Test("A2", "Does one rear camera zoom over all lenses?", ::zoomRange),
        Test("A3", "Can two physical cameras stream at once?", ::twoPhysicalStreams),
        Test("A4", "Does each rear lens offer RAW?", ::rawOffered),
        Test("A5", "Does full-resolution RAW work?", ::fullResolutionRaw),
        Test("A6", "Does the camera follow manual exposure settings?", ::manualSensor),
        Test("A7", "Is the RAW metadata complete?", ::rawMetadata),
        Test("A8", "Are noise reduction and edge enhancement off when asked?", ::processingOff),
        Test("SESSIONS", "Which stream combinations does the phone accept?", ::sessionChecks),
        Test("A10", "Can the phone write and show HDR and 10-bit stills?", ::hdrStills),
        Test("A11", "Can the main camera record 10-bit HLG, and stabilize video?", ::video),
        Test("A9", "Can RAW and preview run together at 30 fps for five minutes?", ::rawRing),
        Test("A13", "Do RAW and YUV frames get into Vulkan without a copy?", ::vulkanImport),
    )

    /**
     * Runs the tests in [ids], or all of them if it is empty. Calls [onResult] after each one.
     * It encodes the data once here, so that a number JSON cannot hold costs one test and not the whole run.
     */
    fun run(ids: Set<String>, onStart: (String) -> Unit, onResult: (TestResult) -> Unit) {
        tests.filter { ids.isEmpty() || it.id in ids }.forEach { test ->
            onStart("${test.id}: ${test.question}")
            val verdict = try {
                test.run().also { Json.encodeToString(it.data) }
            } catch (e: Exception) {
                Verdict(Outcome.ERROR, e.toString(), JsonNull)
            }
            onResult(TestResult(test.id, test.question, verdict.outcome, verdict.reason, verdict.data))
        }
    }

    /**
     * Tries every way to reach every camera.
     * It also tries IDs that the phone leaves out of its list. Those never count for the outcome, but the reason names them.
     */
    private fun lensAccess(): Verdict {
        val confirmed = mutableSetOf<Lens>()
        val unconfirmed = mutableSetOf<Lens>()
        val outsideTheList = mutableListOf<String>()
        val data = buildJsonArray {
            for (camera in cameras) {
                for (route in report.routesTo(camera.id)) {
                    measure(camera, route) {
                        val isThisLens = putFrames(camera, route)
                        camera.lens?.let { (if (isThisLens) confirmed else unconfirmed) += it }
                    }
                }
            }
            for (camera in camerasOutsideTheList()) {
                val route = Route(camera.id, null)
                measure(camera, route) {
                    put("outsideTheList", true)
                    put("focalLengthsMm", camera.details?.lens?.focalLengthsMm.toString())
                    put("rawCapability", "RAW" in camera.details?.capabilities.orEmpty())
                    putFrames(camera, route)
                    outsideTheList += "${camera.id} (${camera.details?.facing} ${camera.lens ?: ""})"
                }
            }
        }
        val unproven = Lens.entries - confirmed
        val verdict = if (unproven.isNotEmpty() && unconfirmed.containsAll(unproven)) {
            Verdict(Outcome.INCONCLUSIVE, "All rear lenses give frames, but the metadata does not confirm $unproven.", data)
        } else {
            allLensesVerdict(confirmed, data)
        }
        val extra = if (outsideTheList.isEmpty()) "" else " These IDs are not in the phone's list but give frames: $outsideTheList."
        return verdict.copy(reason = verdict.reason + extra).orErrorIfBroken()
    }

    /** Gets frames and returns whether the metadata confirms the lens. Throws if too few frames arrive. */
    private fun JsonObjectBuilder.putFrames(camera: CameraReport, route: Route): Boolean {
        val size = camera.sizes("YUV_420_888").previewSize() ?: throw RefusedException("No YUV size")
        return rig.open(route) {
            val yuv = stream(ImageFormat.YUV_420_888, size)
            configure(yuv)
            val focalLength = repeatRequest(request(), skip = 10, count = 20).last().ofLens()?.get(CaptureResult.LENS_FOCAL_LENGTH)
            val confirmed = isLensConfirmed(route, focalLength, camera.details?.lens?.focalLengthsMm.orEmpty())
            put("frames", yuv.timestamps.size)
            put("focalLengthMm", focalLength)
            put("lensConfirmed", confirmed)
            check(yuv.timestamps.size >= 10) { "Results arrived, but too few frames" }
            confirmed
        }
    }

    private fun camerasOutsideTheList(): List<CameraReport> {
        val manager = context.getSystemService(CameraManager::class.java)
        val known = report.cameras.map { it.id }.toSet()
        return (0..127).map(Int::toString).filter { it !in known }
            .map { manager.readCamera(it, listed = false) }
            .filter { it.details != null }
    }

    private fun zoomRange(): Verdict {
        val verdicts = mutableListOf<Pair<Outcome, String>>()
        val data = buildJsonArray {
            for (camera in cameras.filter { it.listed }) {
                measure(camera, Route(camera.id, null)) {
                    val range = camera.details?.zoomRatioRange
                    val min = range?.min ?: throw RefusedException("No zoom ratio range")
                    val max = range.max ?: throw RefusedException("No zoom ratio range")
                    val lenses = mutableSetOf<Lens>()
                    val focalLengths = mutableSetOf<Float>()
                    rig.open(Route(camera.id, null)) {
                        configure(stream(ImageFormat.YUV_420_888, checkNotNull(camera.sizes("YUV_420_888").previewSize())))
                        putJsonArray("steps") {
                            for (ratio in zoomSteps(min, max)) {
                                addJsonObject {
                                    val result =
                                        repeatRequest(request { set(CaptureRequest.CONTROL_ZOOM_RATIO, ratio) }, skip = 30, count = 1)
                                            .last()
                                    val activeId = result.get(CaptureResult.LOGICAL_MULTI_CAMERA_ACTIVE_PHYSICAL_ID)
                                    val focalLength = result.get(CaptureResult.LENS_FOCAL_LENGTH)
                                    put("asked", ratio)
                                    put("got", result.get(CaptureResult.CONTROL_ZOOM_RATIO))
                                    put("activePhysicalId", activeId)
                                    put("focalLengthMm", focalLength)
                                    cameras.find { it.id == activeId }?.lens?.let(lenses::add)
                                    focalLength?.let(focalLengths::add)
                                }
                            }
                        }
                    }
                    if (camera.isRear) verdicts += zoomVerdict(min, max, lenses, focalLengths)
                }
            }
        }
        val best = verdicts.minByOrNull { it.first }
        return Verdict(best?.first ?: Outcome.FAIL, best?.second ?: "No rear camera gave zoom results.", data).orErrorIfBroken()
    }

    private fun twoPhysicalStreams(): Verdict {
        val working = mutableListOf<String>()
        val data = buildJsonArray {
            for (logical in cameras.filter { it.listed }) {
                val physical = cameras.filter { it.id in logical.details?.physicalIds.orEmpty() }
                for ((i, first) in physical.withIndex()) {
                    for (second in physical.drop(i + 1)) {
                        measure(logical, Route(logical.id, null)) {
                            put("first", first.id)
                            put("second", second.id)
                            put("syncType", logical.details?.sensorSyncType)
                            rig.open(Route(logical.id, null)) {
                                val streams = listOf(first, second).map {
                                    val size = it.sizes("YUV_420_888").previewSize() ?: throw RefusedException("No YUV size")
                                    stream(ImageFormat.YUV_420_888, size, physicalId = it.id)
                                }.toTypedArray()
                                put("supported", supports(*streams))
                                configure(*streams)
                                val offsets = repeatRequest(request(), skip = 15, count = 60).mapNotNull { result ->
                                    val times = listOf(first, second).map {
                                        result.physicalCameraTotalResults[it.id]?.get(CaptureResult.SENSOR_TIMESTAMP)
                                    }
                                    val a = times[0]
                                    val b = times[1]
                                    if (a == null || b == null) null else abs(a - b) / 1e6
                                }
                                val frames = streams.map { it.timestamps.size }
                                put("firstFrames", frames[0])
                                put("secondFrames", frames[1])
                                put("resultsWithBothTimestamps", offsets.size)
                                put("medianOffsetMs", offsets.takeIf { it.isNotEmpty() }?.median())
                                if (logical.isRear && frames.all { it >= 30 } && offsets.isNotEmpty() &&
                                    offsets.median() <= MAX_OFFSET_MS
                                ) {
                                    working += "${first.id} (${first.lens}) and ${second.id} (${second.lens})"
                                }
                            }
                        }
                    }
                }
            }
        }
        return if (working.isEmpty()) {
            Verdict(Outcome.FAIL, "No two rear physical cameras ran together with timestamps within $MAX_OFFSET_MS ms.", data)
                .orErrorIfBroken()
        } else {
            Verdict(Outcome.PASS, "Ran together: ${working.joinToString("; ")}.", data)
        }
    }

    private fun rawOffered(): Verdict {
        val working = mutableSetOf<Lens>()
        val data = buildJsonArray {
            for (camera in cameras) {
                measure(camera, route = null) {
                    val capability = "RAW" in camera.details?.capabilities.orEmpty()
                    val sizes = camera.sizes("RAW_SENSOR")
                    put("rawCapability", capability)
                    putJsonArray("sizes") { sizes.forEach { add(JsonPrimitive("${it.width}x${it.height}")) } }
                    if (capability && sizes.isNotEmpty()) camera.lens?.let(working::add)
                }
            }
        }
        return allLensesVerdict(working, data)
    }

    private fun fullResolutionRaw(): Verdict {
        val working = mutableMapOf<Lens, String>()
        var largest = 0L
        val data = buildJsonArray {
            for (camera in cameras) {
                measureAnyRoute(camera) { route ->
                    val maximum = camera.details?.maximumResolutionStreams.sizesOf("RAW_SENSOR").maxByOrNull { it.pixels }
                    val normal = camera.sizes("RAW_SENSOR").maxByOrNull { it.pixels }
                    val size = listOfNotNull(maximum, normal).maxByOrNull { it.pixels } ?: throw RefusedException("No RAW size")
                    val maximumMode = size == maximum
                    if (camera.lens != null) largest = maxOf(largest, size.pixels)
                    put("size", "${size.width}x${size.height}")
                    put("maximumResolutionMode", maximumMode)
                    put("remosaicCapability", "REMOSAIC_REPROCESSING" in camera.details?.capabilities.orEmpty())
                    rig.open(route) {
                        val preview = stream(ImageFormat.PRIVATE, checkNotNull(camera.sizes("PRIVATE").previewSize()))
                        put("previewSessionMs", configure(preview))
                        repeatRequest(request(), skip = 30, count = 1)

                        val levels = LinkedBlockingQueue<IntRange>()
                        val raw = stream(ImageFormat.RAW_SENSOR, size, maximumResolution = maximumMode) { levels.add(it.rawLevels()) }
                        put("rawSessionMs", configure(raw))
                        val start = System.nanoTime()
                        val result = capture(
                            request(CameraDevice.TEMPLATE_STILL_CAPTURE) {
                                if (maximumMode) {
                                    set(CaptureRequest.SENSOR_PIXEL_MODE, CameraMetadata.SENSOR_PIXEL_MODE_MAXIMUM_RESOLUTION)
                                }
                            },
                        )
                        val level = checkNotNull(levels.poll(20, TimeUnit.SECONDS)) { "The result came without an image" }
                        put("captureMs", (System.nanoTime() - start) / 1e6)
                        val metadata = result.ofLens() ?: throw RefusedException(NO_METADATA)
                        val exposure = metadata.get(CaptureResult.SENSOR_EXPOSURE_TIME)
                        val noise = metadata.get(CaptureResult.SENSOR_NOISE_PROFILE)
                        put("lowestLevel", level.first)
                        put("highestLevel", level.last)
                        put("exposureTimeNs", exposure)
                        put("noiseProfile", noise != null)
                        put("pixelMode", metadata.get(CaptureResult.SENSOR_PIXEL_MODE))
                        put("binningFactorUsed", metadata.get(CaptureResult.SENSOR_RAW_BINNING_FACTOR_USED))
                        if (size.pixels >= FULL_RESOLUTION_PIXELS && level.first < level.last && exposure != null && noise != null) {
                            camera.lens?.let { working[it] = "${size.width}x${size.height}" }
                        }
                    }
                }
            }
        }
        return if (Lens.MAIN in working) {
            Verdict(Outcome.PASS, "Captured with valid metadata: $working.", data)
        } else {
            Verdict(Outcome.FAIL, "No full RAW frame from the main lens. The largest rear RAW size is ${largest / 1_000_000} MP.", data)
                .orErrorIfBroken()
        }
    }

    private fun manualSensor(): Verdict = perRearLens { camera, route ->
        if ("MANUAL_SENSOR" !in camera.details?.capabilities.orEmpty()) throw RefusedException("No MANUAL_SENSOR capability")
        rig.open(route) {
            val brightness = LinkedBlockingQueue<Double>()
            val size = checkNotNull(camera.sizes("YUV_420_888").previewSize())
            configure(
                stream(ImageFormat.YUV_420_888, size) {
                    if (brightness.size >= 8) brightness.poll()
                    brightness.add(it.centerLuma().mean)
                },
            )
            val auto = repeatRequest(request(), skip = 60, count = 1).last().ofLens() ?: throw RefusedException(NO_METADATA)
            val exposure = checkNotNull(auto.get(CaptureResult.SENSOR_EXPOSURE_TIME)).coerceIn(500_000, 30_000_000)
            val iso = checkNotNull(auto.get(CaptureResult.SENSOR_SENSITIVITY)).coerceIn(camera.isoRange())
            val levels = listOf(exposure / 2 to 33_333_333L, exposure * 3 / 2 to 50_000_000L).map { (time, duration) ->
                brightness.clear()
                val results = repeatRequest(request { manual(time, iso, duration) }, skip = 20, count = 8).map { it.ofLens() }
                val exact = results.all {
                    isClose(time, it?.get(CaptureResult.SENSOR_EXPOSURE_TIME)) &&
                        isClose(iso.toLong(), it?.get(CaptureResult.SENSOR_SENSITIVITY)?.toLong())
                }
                check(brightness.isNotEmpty()) { "Results arrived, but no images" }
                val level = brightness.toList().average()
                putJsonObject("exposure${time / 1000}us") {
                    put("askedIso", iso)
                    put("gotIso", results.last()?.get(CaptureResult.SENSOR_SENSITIVITY))
                    put("askedExposureNs", time)
                    put("gotExposureNs", results.last()?.get(CaptureResult.SENSOR_EXPOSURE_TIME))
                    put("askedFrameDurationNs", duration)
                    put("gotFrameDurationNs", results.last()?.get(CaptureResult.SENSOR_FRAME_DURATION))
                    put("frameDurationFollows", results.all { isClose(duration, it?.get(CaptureResult.SENSOR_FRAME_DURATION)) })
                    put("brightness", level)
                }
                exact to level
            }
            when {
                levels.any { !it.first } -> Outcome.FAIL to "the result does not match the request"

                levels[1].second > levels[0].second + 2 -> Outcome.PASS to "follows the request"

                else ->
                    Outcome.INCONCLUSIVE to "the metadata matches, but the picture did not get brighter. " +
                        "The scene may be too dark or too bright"
            }
        }
    }

    private fun rawMetadata(): Verdict = perRearLens { camera, route ->
        val size = camera.sizes("RAW_SENSOR").binnedSize() ?: throw RefusedException("No RAW size")
        val fixed = context.getSystemService(CameraManager::class.java).getCameraCharacteristics(camera.id)
        rig.open(route) {
            configure(stream(ImageFormat.RAW_SENSOR, size))
            val request = request {
                set(CaptureRequest.STATISTICS_LENS_SHADING_MAP_MODE, CameraMetadata.STATISTICS_LENS_SHADING_MAP_MODE_ON)
            }
            val result = repeatRequest(request, skip = 30, count = 1).last().ofLens() ?: throw RefusedException(NO_METADATA)
            val noise = result.get(CaptureResult.SENSOR_NOISE_PROFILE)
            val shading = result.get(CaptureResult.STATISTICS_LENS_SHADING_CORRECTION_MAP)
            val gains = shading?.let { map -> FloatArray(map.gainFactorCount).also { map.copyGainFactors(it, 0) } }
            val white = result.get(CaptureResult.SENSOR_DYNAMIC_WHITE_LEVEL) ?: fixed.get(CameraCharacteristics.SENSOR_INFO_WHITE_LEVEL)
            val black = result.get(CaptureResult.SENSOR_DYNAMIC_BLACK_LEVEL)?.toList()
                ?: fixed.get(CameraCharacteristics.SENSOR_BLACK_LEVEL_PATTERN)
                    ?.let { pattern -> IntArray(4).also { pattern.copyTo(it, 0) }.map { level -> level.toFloat() } }
            val neutral = result.get(CaptureResult.SENSOR_NEUTRAL_COLOR_POINT)
            val twoLights = fixed.get(CameraCharacteristics.SENSOR_REFERENCE_ILLUMINANT2) != null
            val matrices = listOf(
                CameraCharacteristics.SENSOR_COLOR_TRANSFORM1,
                CameraCharacteristics.SENSOR_FORWARD_MATRIX1,
                CameraCharacteristics.SENSOR_CALIBRATION_TRANSFORM1,
            ) + if (twoLights) {
                listOf(
                    CameraCharacteristics.SENSOR_COLOR_TRANSFORM2,
                    CameraCharacteristics.SENSOR_FORWARD_MATRIX2,
                    CameraCharacteristics.SENSOR_CALIBRATION_TRANSFORM2,
                )
            } else {
                emptyList()
            }
            val items = mapOf(
                "noiseProfile" to noise?.all { it.first > 0 && it.second.isFinite() },
                "shadingMap" to gains?.all { it.isFinite() && it >= 1f },
                "blackLevel" to black?.all { it >= 0 && it < (white ?: 0) },
                "whiteLevel" to white?.let { it > 0 },
                "neutralColorPoint" to neutral?.all { it.toFloat() > 0 },
                "referenceIlluminant" to fixed.get(CameraCharacteristics.SENSOR_REFERENCE_ILLUMINANT1)?.let { it > 0 },
                "colorFilter" to fixed.get(CameraCharacteristics.SENSOR_INFO_COLOR_FILTER_ARRANGEMENT)?.let { it >= 0 },
            ) + matrices.associate { key ->
                key.name.substringAfterLast('.') to fixed.get(key)?.let { matrix ->
                    (0..2).all { row -> (0..2).any { column -> matrix.getElement(column, row).toFloat() != 0f } }
                }
            }
            putJsonObject("items") {
                items.forEach { (name, plausible) ->
                    put(
                        name,
                        if (plausible == null) {
                            "missing"
                        } else if (plausible) {
                            "ok"
                        } else {
                            "implausible"
                        },
                    )
                }
            }
            put("whiteLevel", white)
            put("blackLevel", black?.average())
            put("shadingMapSize", shading?.let { "${it.columnCount}x${it.rowCount}" })
            val bad = items.filterValues { it != true }.keys
            if (bad.isEmpty()) Outcome.PASS to "complete" else Outcome.FAIL to "missing or implausible: $bad"
        }
    }

    /**
     * Compares frames with processing off and at the still-capture default.
     * - It changes one mode at a time, because noise also raises the edge measure.
     * - The settings take turns, so a slow change of light affects all of them.
     */
    private fun processingOff(): Verdict = perRearLens { camera, route ->
        if ("OFF" !in camera.details?.noiseReductionModes.orEmpty() || "OFF" !in camera.details?.edgeModes.orEmpty()) {
            throw RefusedException("The camera does not offer the mode OFF")
        }
        rig.open(route) {
            val frames = LinkedBlockingQueue<Luma>(FRAMES_PER_SHOT)
            configure(
                stream(ImageFormat.YUV_420_888, checkNotNull(camera.sizes("YUV_420_888").previewSize())) {
                    if (frames.remainingCapacity() > 0) frames.offer(it.centerLuma())
                },
            )
            val auto = repeatRequest(request(), skip = 60, count = 1).last().ofLens() ?: throw RefusedException(NO_METADATA)
            val defaults = request(CameraDevice.TEMPLATE_STILL_CAPTURE)
            val noiseDefault = checkNotNull(defaults.get(CaptureRequest.NOISE_REDUCTION_MODE))
            val edgeDefault = checkNotNull(defaults.get(CaptureRequest.EDGE_MODE))
            var modesMatch = true

            fun shoot(noiseMode: Int, edgeMode: Int): List<Luma> {
                val result = repeatRequest(
                    request {
                        holdStill(camera, auto)
                        set(CaptureRequest.NOISE_REDUCTION_MODE, noiseMode)
                        set(CaptureRequest.EDGE_MODE, edgeMode)
                    },
                    skip = 15,
                    count = 1,
                ).last().ofLens()
                if (result?.get(CaptureResult.NOISE_REDUCTION_MODE) != noiseMode || result.get(CaptureResult.EDGE_MODE) != edgeMode) {
                    modesMatch = false
                }
                frames.clear()
                return List(FRAMES_PER_SHOT) { checkNotNull(frames.poll(5, TimeUnit.SECONDS)) { "No frame for 5 seconds" } }
            }

            val plain = mutableListOf<List<Luma>>()
            val denoised = mutableListOf<List<Luma>>()
            val sharpened = mutableListOf<List<Luma>>()
            repeat(3) {
                plain += shoot(CameraMetadata.NOISE_REDUCTION_MODE_OFF, CameraMetadata.EDGE_MODE_OFF)
                denoised += shoot(noiseDefault, CameraMetadata.EDGE_MODE_OFF)
                sharpened += shoot(CameraMetadata.NOISE_REDUCTION_MODE_OFF, edgeDefault)
            }
            fun List<List<Luma>>.noise() = map(::temporalNoise).median()
            fun List<List<Luma>>.edges() = map { edgeEnergy(averageOf(it)) }.median()
            val moved = sceneMoved(averageOf(plain.first()), averageOf(plain.last()), plain.noise())
            put("resultModesMatch", modesMatch)
            put("defaultNoiseMode", noiseDefault)
            put("defaultEdgeMode", edgeDefault)
            put("noiseOff", plain.noise())
            put("noiseDefault", denoised.noise())
            put("edgesOff", plain.edges())
            put("edgesDefault", sharpened.edges())
            put("sceneMoved", moved)
            val brightness = plain.first().first().mean
            put("brightness", brightness)
            when {
                brightness !in USABLE_BRIGHTNESS -> Outcome.INCONCLUSIVE to "the scene is too dark or too bright"
                moved -> Outcome.INCONCLUSIVE to "the scene or the phone moved"
                !modesMatch -> Outcome.FAIL to "the result does not show the requested modes"
                !isClearlyHigher(plain.noise(), denoised.noise()) -> Outcome.FAIL to "the noise is the same with noise reduction off"
                !isClearlyHigher(sharpened.edges(), plain.edges()) -> Outcome.FAIL to "the edges are the same with edge enhancement off"
                else -> Outcome.PASS to "off differs from the default"
            }
        }
    }

    private fun sessionChecks(): Verdict {
        var accepted = false
        val data = buildJsonArray {
            for (camera in cameras.filter { it.listed }) {
                measure(camera, Route(camera.id, null)) {
                    val preview = camera.sizes("PRIVATE").previewSize() ?: throw RefusedException("No preview size")
                    val analysis = camera.sizes("YUV_420_888").analysisSize() ?: throw RefusedException("No YUV size")
                    val largestYuv = checkNotNull(camera.sizes("YUV_420_888").maxByOrNull { it.pixels })
                    val raw = camera.sizes("RAW_SENSOR").binnedSize()
                    val fullRaw = camera.details?.maximumResolutionStreams.sizesOf("RAW_SENSOR").maxByOrNull { it.pixels }
                    rig.open(Route(camera.id, null)) {
                        val previewStream = stream(ImageFormat.PRIVATE, preview)
                        val analysisStream = stream(ImageFormat.YUV_420_888, analysis)
                        put(
                            "sizes",
                            "preview ${preview.text}, analysis ${analysis.text}, RAW ${raw?.text}, full YUV ${largestYuv.text}, full RAW ${fullRaw?.text}",
                        )
                        put("previewAnalysis", supports(previewStream, analysisStream))
                        put("previewAnalysisYuv", supports(previewStream, analysisStream, stream(ImageFormat.YUV_420_888, largestYuv)))
                        val rawStream = raw?.let { stream(ImageFormat.RAW_SENSOR, it) }
                        val fullRawStream = fullRaw?.let { stream(ImageFormat.RAW_SENSOR, it, maximumResolution = true) }
                        rawStream?.let {
                            val supported = supports(previewStream, analysisStream, it)
                            put("previewAnalysisRaw", supported)
                            if (camera.isRear && supported == true) accepted = true
                        }
                        fullRawStream?.let { put("previewFullRaw", supports(previewStream, it)) }
                        if (rawStream != null && fullRawStream != null) {
                            put("previewAnalysisRawFullRaw", supports(previewStream, analysisStream, rawStream, fullRawStream))
                        }
                    }
                }
            }
        }
        return if (accepted) {
            Verdict(Outcome.PASS, "A rear camera accepts preview, analysis and RAW together.", data)
        } else {
            Verdict(Outcome.FAIL, "No rear camera confirms preview, analysis and RAW together.", data).orErrorIfBroken()
        }
    }

    private fun hdrStills(): Verdict {
        lateinit var ultraHdr: Pair<Outcome, String>
        lateinit var display: Pair<Outcome, String>
        val tenBit = mutableMapOf<String, Pair<Outcome, String>>()
        val data = buildJsonArray {
            addJsonObject {
                put("format", "Ultra HDR JPEG")
                ultraHdr = judge {
                    val gainMap = ultraHdrRoundTrip().gainmap ?: throw RefusedException("The gain map is lost")
                    put("ratio", gainMap.ratioMax[0])
                    put("gainMapIsGradient", gainMap.isGradient())
                    if (abs(gainMap.ratioMax[0] - GAIN_MAP_RATIO) < 0.2f && gainMap.isGradient()) {
                        Outcome.PASS to "valid"
                    } else {
                        Outcome.FAIL to "the gain map changed"
                    }
                }
            }
            for (codec in TenBitCodec.entries) {
                addJsonObject {
                    put("format", codec.stillName)
                    tenBit[codec.stillName] = judge {
                        val file = File.createTempFile("still", null, context.cacheDir)
                        try {
                            val decoded = tenBitRoundTrip(codec, file)
                            val error = decoded.rampError()
                            put("decodedAs", "${decoded.config} ${decoded.colorSpace?.name}")
                            put("rampError", error)
                            put("fileColorTransfer", readFormat(file).intOrNull(MediaFormat.KEY_COLOR_TRANSFER))
                            tenBitVerdict(decoded.isTenBit, error, decoded.colorSpace == ColorSpace.get(ColorSpace.Named.BT2020_HLG))
                        } finally {
                            file.delete()
                        }
                    }
                }
            }
            addJsonObject {
                put("format", "display")
                display = judge {
                    val screen = context.display
                    put("hdrTypes", screen.mode.supportedHdrTypes.contentToString())
                    if (!screen.isHdr) throw RefusedException("not an HDR display")
                    val ratio = showHdr(ultraHdrPicture())
                    put("reportsRatio", screen.isHdrSdrRatioAvailable)
                    put("highestRatio", ratio)
                    displayVerdict(screen.isHdrSdrRatioAvailable, ratio)
                }
            }
        }
        val (outcome, reason) = stillVerdict(ultraHdr, tenBit, display)
        return Verdict(outcome, reason, data)
    }

    /** Each part has its own outcome, so that a camera without HLG still says what it can stabilize. */
    private fun video(): Verdict = perRearLens(deciding = setOf(Lens.MAIN)) { camera, route ->
        val stabilization = rig.open(route) {
            val size = checkNotNull(camera.sizes("PRIVATE").previewSize())
            configure(stream(ImageFormat.PRIVATE, size, usage = HardwareBuffer.USAGE_VIDEO_ENCODE))
            repeatRequest(request(CameraDevice.TEMPLATE_RECORD), skip = 15, count = 1)
            putJsonObject("ois") { attempt { putOis(this@open, camera) } }
            lateinit var modes: Map<String, Pair<Outcome, String>>
            putJsonObject("stabilization") { modes = tryStabilization(this@open, camera) }
            modes
        }
        lateinit var hlg: Pair<Outcome, String>
        putJsonObject("hlg") { hlg = judge { recordHlg(camera, route) } }
        videoVerdict(hlg, stabilization)
    }

    private fun JsonObjectBuilder.putOis(open: OpenCamera, camera: CameraReport) = with(open) {
        val lens = camera.details?.lens
        fun result(configure: CaptureRequest.Builder.() -> Unit): CaptureResult {
            val total = repeatRequest(request(CameraDevice.TEMPLATE_RECORD, configure), skip = 15, count = 1).last()
            return total.ofLens() ?: total
        }
        OIS_MODES.filterKeys { it in lens?.opticalStabilizationModes.orEmpty() }.forEach { (name, mode) ->
            val got =
                result { set(CaptureRequest.LENS_OPTICAL_STABILIZATION_MODE, mode) }.get(CaptureResult.LENS_OPTICAL_STABILIZATION_MODE)
            put("follows$name", got == mode)
        }
        if ("ON" in lens?.oisDataModes.orEmpty()) {
            val on = CameraMetadata.STATISTICS_OIS_DATA_MODE_ON
            val samples = result { set(CaptureRequest.STATISTICS_OIS_DATA_MODE, on) }.get(CaptureResult.STATISTICS_OIS_SAMPLES)
            put("samplesPerFrame", samples?.size)
        }
    }

    /** Turns on every mode the camera lists. The metadata shows that a mode is on, not how well it works. */
    private fun JsonObjectBuilder.tryStabilization(open: OpenCamera, camera: CameraReport): Map<String, Pair<Outcome, String>> =
        STABILIZATION_MODES.filterKeys { it in camera.details?.videoStabilizationModes.orEmpty() }.mapValues { (name, mode) ->
            lateinit var result: Pair<Outcome, String>
            putJsonObject(name) {
                result = judge {
                    val request = open.request(CameraDevice.TEMPLATE_RECORD) { set(CaptureRequest.CONTROL_VIDEO_STABILIZATION_MODE, mode) }
                    val got = open.repeatRequest(request, skip = 15, count = 1).last().get(CaptureResult.CONTROL_VIDEO_STABILIZATION_MODE)
                    if (got == mode) Outcome.PASS to "on" else Outcome.FAIL to "the result has mode $got"
                }
            }
            result
        }

    /**
     * Records at one size after the other, the largest first, until one passes. PRD 5.1 does not ask for a size.
     * AV1 cannot pass. It shows whether the camera gives HLG if the phone has no 10-bit HEVC encoder.
     */
    private fun JsonObjectBuilder.recordHlg(camera: CameraReport, route: Route): Pair<Outcome, String> {
        if ("HLG10" !in camera.details?.dynamicRangeProfiles.orEmpty()) throw RefusedException("no HLG10 profile")
        val sizes = camera.sizes("PRIVATE").videoSizes()
        for (codec in TenBitCodec.entries) {
            val results = sizes.mapNotNull { size ->
                val encoder = codec.findEncoder(size, CodecCapabilities.COLOR_FormatSurface, fps = 30.0) ?: return@mapNotNull null
                lateinit var result: Pair<Outcome, String>
                putJsonObject("$codec ${size.text}") { result = judge { recordHlg(camera, route, codec, encoder, size) } }
                if (result.first == Outcome.PASS) return result
                result
            }
            if (results.isNotEmpty()) return results.best()
        }
        throw RefusedException("no 10-bit encoder for a 16:9 size at 30 fps")
    }

    private fun JsonObjectBuilder.recordHlg(
        camera: CameraReport,
        route: Route,
        codec: TenBitCodec,
        encoder: MediaCodecInfo,
        size: StreamSize,
    ): Pair<Outcome, String> {
        val file = File.createTempFile("hlg", null, context.cacheDir)
        try {
            val timing = HlgRecorder(codec, encoder, size, file).use { recorder ->
                rig.open(route) { recordTo(recorder, this, camera) }.also { recorder.finish() }
            }
            val format = readFormat(file)
            val profile = format.intOrNull(MediaFormat.KEY_PROFILE)
            val transfer = format.intOrNull(MediaFormat.KEY_COLOR_TRANSFER)
            put("encoder", encoder.name)
            putJsonObject("video") { put(timing) }
            put("fileProfile", profile)
            put("fileColorTransfer", transfer)
            return hlgVerdict(
                codec,
                size.text,
                timing,
                VIDEO_SECONDS,
                isHlg = transfer?.let { it == MediaFormat.COLOR_TRANSFER_HLG },
                isTenBit = profile?.let { it == codec.profile },
            )
        } finally {
            file.delete()
        }
    }

    private fun JsonObjectBuilder.recordTo(recorder: HlgRecorder, open: OpenCamera, camera: CameraReport): FrameTiming = with(open) {
        val steady30 = camera.details?.targetFpsRanges.orEmpty().any { it.min == 30 && it.max == 30 }
        configure(hlgOutput(recorder.surface))
        repeatRequest(
            request(CameraDevice.TEMPLATE_RECORD) { if (steady30) set(CaptureRequest.CONTROL_AE_TARGET_FPS_RANGE, Range(30, 30)) },
            skip = 30,
            count = 1,
        )
        recorder.timestampsNs.clear()
        Thread.sleep(VIDEO_SECONDS * 1000L)
        val timing = frameTiming(recorder.timestampsNs.toList())
        putJsonObject("stabilization") { tryStabilization(open, camera) }
        stop()
        timing
    }

    /** Uses the first main camera and route that the phone does not refuse. */
    private fun rawRing(): Verdict {
        val withRaw = cameras.filter { it.sizes("RAW_SENSOR").isNotEmpty() }
        if (withRaw.isEmpty()) return Verdict(Outcome.FAIL, "No camera offers RAW.", JsonNull)
        val candidates = withRaw.filter { it.lens == Lens.MAIN }.ifEmpty { withRaw.filter { it.isRear } }.ifEmpty { withRaw }
        lateinit var outcome: Pair<Outcome, String>
        val data = buildJsonArray {
            val failures = candidates.map { camera ->
                measureAnyRoute(camera) { route -> outcome = holdRing(camera, route) } ?: return@buildJsonArray
            }
            outcome = failures.maxBy { it.first }
        }
        return Verdict(outcome.first, outcome.second, data)
    }

    /**
     * Holds the last eight RAW frames, as the ring buffer of PRD 7.3 does, next to a preview.
     * - The exposure is fixed and short if the camera allows it, so a dark scene cannot slow the stream down.
     * - Two short runs, without RAW and without holding frames, show what costs the frame rate.
     */
    private fun JsonObjectBuilder.holdRing(camera: CameraReport, route: Route): Pair<Outcome, String> {
        val power = context.getSystemService(PowerManager::class.java)
        val rawSize = checkNotNull(camera.sizes("RAW_SENSOR").binnedSize())
        val steady30 = camera.details?.targetFpsRanges.orEmpty().any { it.min == 30 && it.max == 30 }
        put("rawSize", rawSize.text)
        put("fixed30FpsRange", steady30)
        return rig.open(route) {
            fun CaptureRequest.Builder.steady() {
                if (steady30) set(CaptureRequest.CONTROL_AE_TARGET_FPS_RANGE, Range(30, 30))
            }
            val preview = stream(ImageFormat.PRIVATE, checkNotNull(camera.sizes("PRIVATE").previewSize()))
            configure(preview)
            val auto = repeatRequest(request { steady() }, skip = 60, count = 1).last().ofLens()
            val exposure = auto?.get(CaptureResult.SENSOR_EXPOSURE_TIME)
            val iso = auto?.get(CaptureResult.SENSOR_SENSITIVITY)
            val manual = "MANUAL_SENSOR" in camera.details?.capabilities.orEmpty() && exposure != null && iso != null

            fun start(): CaptureResult? = repeatRequest(
                request {
                    steady()
                    if (manual) manual(min(exposure, SHORT_EXPOSURE_NS), iso, 33_333_333)
                },
                skip = 60,
                count = 1,
            ).last().ofLens()

            fun shortRunFps(): Double {
                start()
                return frameTiming(preview.timestamps.takeLast(45)).fps
            }
            put("fpsOfPreviewAlone", shortRunFps())
            configure(stream(ImageFormat.RAW_SENSOR, rawSize), preview)
            put("fpsWithRawNotHeld", shortRunFps())

            val raw = stream(ImageFormat.RAW_SENSOR, rawSize, held = 8)
            configure(raw, preview)
            val steady = start()
            put("exposureTimeNs", steady?.get(CaptureResult.SENSOR_EXPOSURE_TIME))
            put("frameDurationNs", steady?.get(CaptureResult.SENSOR_FRAME_DURATION))
            raw.timestamps.clear()
            preview.timestamps.clear()
            failedFrames.set(0)
            lostBuffers.set(0)
            val startTemperature = batteryTemperature()
            var worstStatus = power.currentThermalStatus
            put("headroomAtStart", power.getThermalHeadroom(0).takeIf { it.isFinite() })
            var seconds = 0
            while (seconds < ringSeconds && worstStatus < PowerManager.THERMAL_STATUS_SEVERE) {
                Thread.sleep(1000)
                seconds++
                worstStatus = maxOf(worstStatus, power.currentThermalStatus)
            }
            stop()
            put("seconds", seconds)
            val rawTiming = frameTiming(raw.timestamps.toList())
            val previewTiming = frameTiming(preview.timestamps.toList())
            val lost = failedFrames.get() + lostBuffers.get()
            putJsonObject("raw") { put(rawTiming) }
            putJsonObject("preview") { put(previewTiming) }
            put("failedFramesAndLostBuffers", lost)
            put("batteryCelsiusAtStart", startTemperature)
            put("batteryCelsiusAtEnd", batteryTemperature())
            put("headroomAtEnd", power.getThermalHeadroom(0).takeIf { it.isFinite() })
            put("worstThermalStatus", worstStatus)
            val summary = "In %d seconds RAW gave %d frames at %.1f fps with %d dropped, and the preview %d at %.1f fps with %d."
                .format(
                    Locale.ROOT,
                    seconds,
                    rawTiming.frames,
                    rawTiming.fps,
                    rawTiming.dropped,
                    previewTiming.frames,
                    previewTiming.fps,
                    previewTiming.dropped,
                )
            when {
                worstStatus >= PowerManager.THERMAL_STATUS_SEVERE -> Outcome.FAIL to "The phone got too hot. $summary"
                !isSustained(rawTiming, seconds) || !isSustained(previewTiming, seconds) || lost > 0 -> Outcome.FAIL to summary
                !camera.isRear -> Outcome.INCONCLUSIVE to "Not a rear camera. $summary"
                ringSeconds < FULL_RING_SECONDS -> Outcome.INCONCLUSIVE to "Too short to pass. $summary"
                else -> Outcome.PASS to summary
            }
        }
    }

    /** Runs last, because a driver that crashes here ends the app. */
    private fun vulkanImport(): Verdict {
        val vulkan = VulkanImport(context.assets)
        return perRearLens { camera, route ->
            rig.open(route) {
                configure(stream(ImageFormat.YUV_420_888, checkNotNull(camera.sizes("YUV_420_888").previewSize())))
                repeatRequest(request(), skip = 5, count = 1)

                fun JsonObjectBuilder.import(format: Int, size: StreamSize?): Pair<Outcome, String> {
                    val frame = importFrame(vulkan, format, size ?: throw RefusedException("the camera does not offer it"))
                    put("size", size.text)
                    put("driver", frame.info)
                    put("channel", frame.match.channel)
                    put("matchingPoints", frame.match.share)
                    put("worstError", frame.match.worst)
                    put("detail", frame.match.detail)
                    return importVerdict(frame.match)
                }
                lateinit var yuv: Pair<Outcome, String>
                lateinit var raw: Pair<Outcome, String>
                putJsonObject("yuv") { yuv = judge { import(ImageFormat.YUV_420_888, camera.sizes("YUV_420_888").previewSize()) } }
                putJsonObject("raw") { raw = judge { import(ImageFormat.RAW_SENSOR, camera.sizes("RAW_SENSOR").binnedSize()) } }
                maxOf(yuv.first, raw.first) to "YUV ${yuv.second}, RAW ${raw.second}"
            }
        }
    }

    /**
     * Imports one frame after the exposure has settled. That happens on the camera thread, where the image is open.
     * The same stream runs without the GPU first, so that a stream that stops with it is an answer and not a broken test.
     */
    private fun OpenCamera.importFrame(vulkan: VulkanImport, format: Int, size: StreamSize): ImportedFrame {
        configure(stream(format, size))
        repeatRequest(request(), skip = 5, count = 1)
        val result = CompletableFuture<ImportedFrame>()
        val frames = AtomicInteger()
        configure(
            stream(format, size, usage = VulkanImport.USAGE) { image ->
                if (frames.incrementAndGet() != FRAMES_TO_SETTLE) return@stream
                try {
                    result.complete(vulkan.read(image))
                } catch (e: Exception) {
                    result.completeExceptionally(e)
                }
            },
        )
        try {
            repeatRequest(request(), skip = 0, count = 1)
            return result.await("Importing the frame")
        } catch (e: IllegalStateException) {
            throw if (frames.get() == 0) RefusedException("the camera gives no frames that the GPU may read") else e
        }
    }

    /** Runs [measureLens] on every camera. The worst outcome of the [deciding] lenses is the outcome of the test. */
    private fun perRearLens(
        deciding: Set<Lens> = Lens.entries.toSet(),
        measureLens: JsonObjectBuilder.(CameraReport, Route) -> Pair<Outcome, String>,
    ): Verdict {
        val results = mutableListOf<Pair<Lens, Pair<Outcome, String>>>()
        val data = buildJsonArray {
            for (camera in cameras) {
                lateinit var result: Pair<Outcome, String>
                val failure = measureAnyRoute(camera) { route ->
                    result = measureLens(camera, route)
                    put("outcome", result.first.name)
                    put("reason", result.second)
                }
                camera.lens?.let { results += it to (failure ?: result) }
            }
        }
        val lenses = bestPerLens(results).toSortedMap()
        val reasons = lenses.map { (lens, result) -> "$lens: ${result.second}." } +
            (Lens.entries - lenses.keys).map { "$it: not in the phone's camera list." }
        return Verdict(
            lenses.filterKeys { it in deciding }.values.maxOfOrNull { it.first } ?: Outcome.FAIL,
            reasons.joinToString(" "),
            data,
        )
    }

    private fun allLensesVerdict(working: Set<Lens>, data: JsonArray): Verdict {
        val missing = Lens.entries - working
        return if (missing.isEmpty()) {
            Verdict(Outcome.PASS, "Works on all three rear lenses.", data)
        } else {
            Verdict(Outcome.FAIL, "Works on: ${working.sorted().ifEmpty { "none" }}. Missing: $missing.", data)
        }
    }

    /**
     * Measures [camera] through one route after the other, until [block] runs to its end.
     * If it never does, it returns the worst failure, because a broken measurement leaves the answer open.
     */
    private fun JsonArrayBuilder.measureAnyRoute(camera: CameraReport, block: JsonObjectBuilder.(Route) -> Unit): Pair<Outcome, String>? {
        val failures = report.routesTo(camera.id).map { route -> measure(camera, route) { block(route) } ?: return null }
        return failures.maxBy { it.first }
    }

    /**
     * Adds one entry for [camera]. If [block] fails, the entry keeps what was measured and says why it ended.
     * Returns the failure, or `null` if there was none.
     */
    private fun JsonArrayBuilder.measure(
        camera: CameraReport,
        route: Route?,
        block: JsonObjectBuilder.() -> Unit,
    ): Pair<Outcome, String>? {
        var failure: Pair<Outcome, String>? = null
        addJsonObject {
            put("camera", camera.id)
            put("facing", camera.details?.facing)
            put("lens", camera.lens?.name)
            route?.let { put("route", if (it.physicalId == null) "open ${it.openId}" else "physical stream of ${it.openId}") }
            failure = attempt(block)
        }
        return failure
    }

    /** Runs [block]. If it fails, this object says why, and the failure is returned. */
    private fun JsonObjectBuilder.attempt(block: JsonObjectBuilder.() -> Unit): Pair<Outcome, String>? = try {
        block()
        null
    } catch (e: RefusedException) {
        put("refused", e.message)
        Outcome.FAIL to e.message.orEmpty()
    } catch (e: Exception) {
        put("error", e.toString())
        Outcome.ERROR to "the test broke, see the error in the data"
    }

    /** Like [attempt], for a part of a test that has an outcome of its own. */
    private fun JsonObjectBuilder.judge(block: JsonObjectBuilder.() -> Pair<Outcome, String>): Pair<Outcome, String> {
        lateinit var result: Pair<Outcome, String>
        val outcome = attempt { result = block() } ?: result
        put("outcome", outcome.first.name)
        put("reason", outcome.second)
        return outcome
    }

    /** Fixes exposure, white balance and focus. Shorter exposure and higher ISO bring out the noise. */
    private fun CaptureRequest.Builder.holdStill(camera: CameraReport, auto: CaptureResult) {
        set(CaptureRequest.CONTROL_AWB_LOCK, true)
        val exposure = auto.get(CaptureResult.SENSOR_EXPOSURE_TIME)
        val iso = auto.get(CaptureResult.SENSOR_SENSITIVITY)
        if ("MANUAL_SENSOR" !in camera.details?.capabilities.orEmpty() || exposure == null || iso == null) {
            set(CaptureRequest.CONTROL_AE_LOCK, true)
            return
        }
        val gain = min(8.0, (camera.details?.sensor?.maxAnalogIso ?: iso).toDouble() / iso).coerceAtLeast(1.0)
        manual((exposure / gain).toLong(), (iso * gain).toInt().coerceIn(camera.isoRange()), 33_333_333)
        auto.get(CaptureResult.LENS_FOCUS_DISTANCE)?.let {
            set(CaptureRequest.CONTROL_AF_MODE, CameraMetadata.CONTROL_AF_MODE_OFF)
            set(CaptureRequest.LENS_FOCUS_DISTANCE, it)
        }
    }

    private fun CaptureRequest.Builder.manual(exposureNs: Long, iso: Int, frameDurationNs: Long) {
        set(CaptureRequest.CONTROL_AE_MODE, CameraMetadata.CONTROL_AE_MODE_OFF)
        set(CaptureRequest.SENSOR_EXPOSURE_TIME, exposureNs)
        set(CaptureRequest.SENSOR_SENSITIVITY, iso)
        set(CaptureRequest.SENSOR_FRAME_DURATION, frameDurationNs)
    }

    private fun JsonObjectBuilder.put(timing: FrameTiming) {
        put("frames", timing.frames)
        put("fps", timing.fps)
        put("dropped", timing.dropped)
        put("longestGapMs", timing.longestGapMs)
    }

    private fun batteryTemperature(): Double? = context.registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
        ?.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, -1)?.takeIf { it >= 0 }?.let { it / 10.0 }

    private val CameraReport.isRear: Boolean get() = details?.facing == "BACK"

    private fun CameraReport.sizes(format: String): List<StreamSize> = details?.streams.sizesOf(format)

    private fun CameraReport.isoRange(): IntRange = checkNotNull(details?.sensor?.isoRange) { "No ISO range" }.let { it.min..it.max }

    private val StreamSize.text: String get() = "${width}x$height"

    private companion object {
        const val NO_METADATA = "No metadata for this lens"
        const val MAX_OFFSET_MS = 5.0
        const val FULL_RESOLUTION_PIXELS = 40_000_000L
        const val FULL_RING_SECONDS = 300
        const val FRAMES_PER_SHOT = 8
        const val SHORT_EXPOSURE_NS = 16_000_000L
        const val VIDEO_SECONDS = 5
        const val FRAMES_TO_SETTLE = 30
        val USABLE_BRIGHTNESS = 30.0..225.0
        val OIS_MODES = mapOf(
            "OFF" to CameraMetadata.LENS_OPTICAL_STABILIZATION_MODE_OFF,
            "ON" to CameraMetadata.LENS_OPTICAL_STABILIZATION_MODE_ON,
        )
        val STABILIZATION_MODES = mapOf(
            "ON" to CameraMetadata.CONTROL_VIDEO_STABILIZATION_MODE_ON,
            "PREVIEW_STABILIZATION" to CameraMetadata.CONTROL_VIDEO_STABILIZATION_MODE_PREVIEW_STABILIZATION,
        )
    }
}

private fun Image.centerLuma(size: Int = 256): Luma {
    val plane = planes[0]
    val left = (width - size) / 2
    val top = (height - size) / 2
    val pixels = FloatArray(size * size) { i ->
        val offset = (top + i / size) * plane.rowStride + (left + i % size) * plane.pixelStride
        (plane.buffer.get(offset).toInt() and 0xFF).toFloat()
    }
    return Luma(size, pixels)
}

/** The lowest and highest value of about 10,000 samples of a RAW16 frame. */
private fun Image.rawLevels(): IntRange {
    val values = planes[0].buffer.asShortBuffer()
    val step = (values.limit() / 10_007).coerceAtLeast(1)
    val samples = (0 until values.limit() step step).map { values.get(it).toInt() and 0xFFFF }
    return samples.min()..samples.max()
}
