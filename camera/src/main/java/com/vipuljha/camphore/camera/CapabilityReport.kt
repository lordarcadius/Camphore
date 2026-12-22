package com.vipuljha.camphore.camera

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

/**
 * What every camera on this device says it can do (PRD 7.1).
 * - `null` means the device does not report the value. An empty list means it reports none.
 * - NaN and infinity are written as `null`, because JSON cannot hold them.
 * - A constant this app does not know is written as `UNKNOWN_<number>`.
 */
@Serializable
data class CapabilityReport(
    val schema: String = "camphore.capability-report/1",
    val device: DeviceInfo,
    val concurrentCameraIds: List<List<String>>,
    val cameras: List<CameraReport>,
) {
    fun toJson(): String = JSON.encodeToString(this)

    companion object {
        private val JSON = Json {
            encodeDefaults = true
            prettyPrint = true
        }

        fun fromJson(json: String): CapabilityReport = JSON.decodeFromString(json)
    }
}

/** [appPackage] is the app that made the report, because a phone can show different cameras to different apps. */
@Serializable
data class DeviceInfo(
    val manufacturer: String,
    val brand: String,
    val model: String,
    val device: String,
    val product: String,
    val socManufacturer: String,
    val socModel: String,
    val androidRelease: String,
    val sdk: Int,
    val securityPatch: String,
    val buildFingerprint: String,
    val appPackage: String,
)

/** [listed] is false for a physical camera that is reachable only through its logical camera. */
@Serializable
data class CameraReport(
    val id: String,
    val listed: Boolean,
    val error: String?,
    val details: CameraDetails?,
)

@Serializable
data class CameraDetails(
    val physicalIds: List<String>,
    val facing: String?,
    val hardwareLevel: String?,
    val capabilities: List<String>?,
    val sensorSyncType: String?,
    val lens: LensInfo,
    val sensor: SensorInfo,
    val zoomRatioRange: Bounds<Float?>?,
    val targetFpsRanges: List<Bounds<Int>>?,
    val videoStabilizationModes: List<String>?,
    val noiseReductionModes: List<String>?,
    val edgeModes: List<String>?,
    val dynamicRangeProfiles: List<String>?,
    val streamUseCases: List<String>?,
    val streams: List<StreamFormat>?,
    val maximumResolutionStreams: List<StreamFormat>?,
    val keys: MetadataKeys,
)

@Serializable
data class LensInfo(
    val focalLengthsMm: List<Float?>?,
    val apertures: List<Float?>?,
    val minimumFocusDistanceDiopters: Float?,
    val opticalStabilizationModes: List<String>?,
    val oisDataModes: List<String>?,
)

@Serializable
data class SensorInfo(
    val physicalSizeMm: PhysicalSize?,
    val orientationDegrees: Int?,
    val colorFilter: String?,
    val timestampSource: String?,
    val exposureTimeRangeNs: Bounds<Long>?,
    val isoRange: Bounds<Int>?,
    val maxAnalogIso: Int?,
    val maxFrameDurationNs: Long?,
    val binningFactor: Dimensions?,
    val arrays: SensorArrays,
    val maximumResolutionArrays: SensorArrays,
)

@Serializable
data class SensorArrays(
    val pixelArray: Dimensions?,
    val activeArray: Area?,
    val preCorrectionActiveArray: Area?,
)

/** [highResolutionSizes] are slower than 20 fps. The device reports them only if it supports burst capture. */
@Serializable
data class StreamFormat(
    val format: String,
    val sizes: List<StreamSize>,
    val highResolutionSizes: List<StreamSize>?,
)

/** A duration of 0 means the device does not report it. */
@Serializable
data class StreamSize(
    val width: Int,
    val height: Int,
    val minFrameDurationNs: Long,
    val stallDurationNs: Long,
)

/** Names only. Values of vendor keys can hold data of one single phone. */
@Serializable
data class MetadataKeys(
    val characteristics: List<String>,
    val request: List<String>,
    val result: List<String>,
    val session: List<String>?,
    val physicalRequest: List<String>?,
)

@Serializable
data class Bounds<T>(val min: T, val max: T)

@Serializable
data class Dimensions(val width: Int, val height: Int)

@Serializable
data class PhysicalSize(val width: Float?, val height: Float?)

@Serializable
data class Area(val left: Int, val top: Int, val right: Int, val bottom: Int)
