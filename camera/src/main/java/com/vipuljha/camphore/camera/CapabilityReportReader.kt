package com.vipuljha.camphore.camera

import android.content.Context
import android.graphics.Rect
import android.hardware.camera2.CameraCharacteristics
import android.hardware.camera2.CameraManager
import android.hardware.camera2.params.StreamConfigurationMap
import android.os.Build
import android.util.Range
import android.util.Size

/**
 * Reads what every camera can do, without opening one. Call it off the main thread.
 * - A physical camera that is not in the camera ID list gets its own entry.
 * - A camera that cannot be read gets an entry with an error, and the others are still read.
 * - Android leaves out some keys when the app does not hold the CAMERA permission.
 */
fun readCapabilityReport(context: Context): CapabilityReport {
    val manager = context.getSystemService(CameraManager::class.java)
    val listedIds = manager.cameraIdList.toList()
    val listed = listedIds.map { manager.readCamera(it, listed = true) }
    val unlistedIds = listed.flatMap { it.details?.physicalIds.orEmpty() }.toSortedSet() - listedIds
    return CapabilityReport(
        device = readDeviceInfo(context.packageName),
        concurrentCameraIds = manager.concurrentCameraIds.map { it.sorted() }.sortedBy { it.joinToString() },
        cameras = listed + unlistedIds.map { manager.readCamera(it, listed = false) },
    )
}

private fun readDeviceInfo(appPackage: String) = DeviceInfo(
    manufacturer = Build.MANUFACTURER,
    brand = Build.BRAND,
    model = Build.MODEL,
    device = Build.DEVICE,
    product = Build.PRODUCT,
    socManufacturer = Build.SOC_MANUFACTURER,
    socModel = Build.SOC_MODEL,
    androidRelease = Build.VERSION.RELEASE,
    sdk = Build.VERSION.SDK_INT,
    securityPatch = Build.VERSION.SECURITY_PATCH,
    buildFingerprint = Build.FINGERPRINT,
    appPackage = appPackage,
)

/** Reads one camera. The entry has an error if the phone does not know [id]. */
fun CameraManager.readCamera(id: String, listed: Boolean): CameraReport =
    try {
        CameraReport(id, listed, error = null, details = getCameraCharacteristics(id).toDetails())
    } catch (e: Exception) {
        CameraReport(id, listed, error = e.toString(), details = null)
    }

private fun CameraCharacteristics.toDetails() = CameraDetails(
    physicalIds = physicalCameraIds.sorted(),
    facing = get(CameraCharacteristics.LENS_FACING)?.let(FACINGS::nameOf),
    hardwareLevel = get(CameraCharacteristics.INFO_SUPPORTED_HARDWARE_LEVEL)?.let(HARDWARE_LEVELS::nameOf),
    capabilities = names(CameraCharacteristics.REQUEST_AVAILABLE_CAPABILITIES, CAPABILITIES),
    sensorSyncType = get(CameraCharacteristics.LOGICAL_MULTI_CAMERA_SENSOR_SYNC_TYPE)?.let(SENSOR_SYNC_TYPES::nameOf),
    lens = readLens(),
    sensor = readSensor(),
    zoomRatioRange = get(CameraCharacteristics.CONTROL_ZOOM_RATIO_RANGE)
        ?.let { Bounds(it.lower.finiteOrNull(), it.upper.finiteOrNull()) },
    targetFpsRanges = get(CameraCharacteristics.CONTROL_AE_AVAILABLE_TARGET_FPS_RANGES)?.map { it.toBounds() },
    videoStabilizationModes =
        names(CameraCharacteristics.CONTROL_AVAILABLE_VIDEO_STABILIZATION_MODES, VIDEO_STABILIZATION_MODES),
    noiseReductionModes =
        names(CameraCharacteristics.NOISE_REDUCTION_AVAILABLE_NOISE_REDUCTION_MODES, NOISE_REDUCTION_MODES),
    edgeModes = names(CameraCharacteristics.EDGE_AVAILABLE_EDGE_MODES, EDGE_MODES),
    dynamicRangeProfiles = get(CameraCharacteristics.REQUEST_AVAILABLE_DYNAMIC_RANGE_PROFILES)
        ?.supportedProfiles?.sorted()?.map(DYNAMIC_RANGE_PROFILES::nameOf),
    streamUseCases = get(CameraCharacteristics.SCALER_AVAILABLE_STREAM_USE_CASES)?.map(STREAM_USE_CASES::nameOf),
    streams = get(CameraCharacteristics.SCALER_STREAM_CONFIGURATION_MAP)?.toFormats(),
    maximumResolutionStreams =
        get(CameraCharacteristics.SCALER_STREAM_CONFIGURATION_MAP_MAXIMUM_RESOLUTION)?.toFormats(),
    keys = MetadataKeys(
        characteristics = keys.map { it.name }.sorted(),
        request = availableCaptureRequestKeys.map { it.name }.sorted(),
        result = availableCaptureResultKeys.map { it.name }.sorted(),
        session = availableSessionKeys?.map { it.name }?.sorted(),
        physicalRequest = availablePhysicalCameraRequestKeys?.map { it.name }?.sorted(),
    ),
)

private fun CameraCharacteristics.readLens() = LensInfo(
    focalLengthsMm = get(CameraCharacteristics.LENS_INFO_AVAILABLE_FOCAL_LENGTHS)?.map { it.finiteOrNull() },
    apertures = get(CameraCharacteristics.LENS_INFO_AVAILABLE_APERTURES)?.map { it.finiteOrNull() },
    minimumFocusDistanceDiopters = get(CameraCharacteristics.LENS_INFO_MINIMUM_FOCUS_DISTANCE)?.finiteOrNull(),
    opticalStabilizationModes =
        names(CameraCharacteristics.LENS_INFO_AVAILABLE_OPTICAL_STABILIZATION, OPTICAL_STABILIZATION_MODES),
    oisDataModes = names(CameraCharacteristics.STATISTICS_INFO_AVAILABLE_OIS_DATA_MODES, OIS_DATA_MODES),
)

private fun CameraCharacteristics.readSensor() = SensorInfo(
    physicalSizeMm = get(CameraCharacteristics.SENSOR_INFO_PHYSICAL_SIZE)
        ?.let { PhysicalSize(it.width.finiteOrNull(), it.height.finiteOrNull()) },
    orientationDegrees = get(CameraCharacteristics.SENSOR_ORIENTATION),
    colorFilter = get(CameraCharacteristics.SENSOR_INFO_COLOR_FILTER_ARRANGEMENT)?.let(COLOR_FILTERS::nameOf),
    timestampSource = get(CameraCharacteristics.SENSOR_INFO_TIMESTAMP_SOURCE)?.let(TIMESTAMP_SOURCES::nameOf),
    exposureTimeRangeNs = get(CameraCharacteristics.SENSOR_INFO_EXPOSURE_TIME_RANGE)?.toBounds(),
    isoRange = get(CameraCharacteristics.SENSOR_INFO_SENSITIVITY_RANGE)?.toBounds(),
    maxAnalogIso = get(CameraCharacteristics.SENSOR_MAX_ANALOG_SENSITIVITY),
    maxFrameDurationNs = get(CameraCharacteristics.SENSOR_INFO_MAX_FRAME_DURATION),
    binningFactor = get(CameraCharacteristics.SENSOR_INFO_BINNING_FACTOR)?.toDimensions(),
    arrays = SensorArrays(
        pixelArray = get(CameraCharacteristics.SENSOR_INFO_PIXEL_ARRAY_SIZE)?.toDimensions(),
        activeArray = get(CameraCharacteristics.SENSOR_INFO_ACTIVE_ARRAY_SIZE)?.toArea(),
        preCorrectionActiveArray = get(CameraCharacteristics.SENSOR_INFO_PRE_CORRECTION_ACTIVE_ARRAY_SIZE)?.toArea(),
    ),
    maximumResolutionArrays = SensorArrays(
        pixelArray = get(CameraCharacteristics.SENSOR_INFO_PIXEL_ARRAY_SIZE_MAXIMUM_RESOLUTION)?.toDimensions(),
        activeArray = get(CameraCharacteristics.SENSOR_INFO_ACTIVE_ARRAY_SIZE_MAXIMUM_RESOLUTION)?.toArea(),
        preCorrectionActiveArray =
            get(CameraCharacteristics.SENSOR_INFO_PRE_CORRECTION_ACTIVE_ARRAY_SIZE_MAXIMUM_RESOLUTION)?.toArea(),
    ),
)

private fun CameraCharacteristics.names(
    key: CameraCharacteristics.Key<IntArray>,
    names: Map<Int, String>,
): List<String>? = get(key)?.map(names::nameOf)

private fun StreamConfigurationMap.toFormats(): List<StreamFormat> = outputFormats.sorted().map { format ->
    StreamFormat(
        format = IMAGE_FORMATS.nameOf(format),
        sizes = getOutputSizes(format)?.toStreamSizes(this, format).orEmpty(),
        highResolutionSizes = getHighResolutionOutputSizes(format)?.toStreamSizes(this, format),
    )
}

private fun Array<Size>.toStreamSizes(map: StreamConfigurationMap, format: Int): List<StreamSize> =
    sortedWith(BY_AREA.reversed()).map { size ->
        StreamSize(
            width = size.width,
            height = size.height,
            minFrameDurationNs = map.getOutputMinFrameDuration(format, size),
            stallDurationNs = map.getOutputStallDuration(format, size),
        )
    }

private val BY_AREA = compareBy<Size>({ it.width.toLong() * it.height }, { it.width })

internal fun Float.finiteOrNull(): Float? = takeIf { it.isFinite() }

private fun <T : Comparable<T>> Range<T>.toBounds() = Bounds(lower, upper)

private fun Size.toDimensions() = Dimensions(width, height)

private fun Rect.toArea() = Area(left, top, right, bottom)
