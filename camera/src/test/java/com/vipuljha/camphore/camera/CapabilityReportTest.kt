package com.vipuljha.camphore.camera

import android.hardware.camera2.CameraMetadata
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Test

class CapabilityReportTest {
    private val details = CameraDetails(
        physicalIds = listOf("5", "6"),
        facing = "BACK",
        hardwareLevel = "LEVEL_3",
        capabilities = emptyList(),
        sensorSyncType = "CALIBRATED",
        lens = LensInfo(
            focalLengthsMm = listOf(5.5f, Float.NaN.finiteOrNull()),
            apertures = listOf(1.75f),
            minimumFocusDistanceDiopters = Float.POSITIVE_INFINITY.finiteOrNull(),
            opticalStabilizationModes = null,
            oisDataModes = null,
        ),
        sensor = SensorInfo(
            physicalSizeMm = PhysicalSize(8f, 6f),
            orientationDegrees = 90,
            colorFilter = "RGGB",
            timestampSource = "REALTIME",
            exposureTimeRangeNs = Bounds(10_000, 30_000_000_000),
            isoRange = Bounds(100, 6400),
            maxAnalogIso = 1600,
            maxFrameDurationNs = 30_000_000_000,
            binningFactor = null,
            arrays = SensorArrays(Dimensions(4000, 3000), Area(0, 0, 4000, 3000), null),
            maximumResolutionArrays = SensorArrays(null, null, null),
        ),
        zoomRatioRange = Bounds(0.5f, 10f),
        targetFpsRanges = listOf(Bounds(15, 30)),
        videoStabilizationModes = listOf("OFF"),
        noiseReductionModes = listOf("OFF"),
        edgeModes = listOf("OFF"),
        dynamicRangeProfiles = null,
        streamUseCases = null,
        streams = listOf(StreamFormat("RAW_SENSOR", listOf(StreamSize(4000, 3000, 33_333_333, 0)), null)),
        maximumResolutionStreams = null,
        keys = MetadataKeys(listOf("a.key"), emptyList(), emptyList(), null, null),
    )

    private val report = CapabilityReport(
        device = DeviceInfo("Maker", "Brand", "Model", "device", "product", "SoC maker", "SoC", "15", 35, "2025-01-01", "print", "app"),
        concurrentCameraIds = listOf(listOf("0", "1")),
        cameras = listOf(
            CameraReport("0", listed = true, error = null, details = details),
            CameraReport("5", listed = false, error = "it broke", details = null),
        ),
    )

    private val json = Json.parseToJsonElement(report.toJson()).jsonObject
    private val cameras = json.getValue("cameras").jsonArray.map { it.jsonObject }
    private val detailsJson = cameras[0].getValue("details").jsonObject

    @Test
    fun jsonNamesItsSchema() {
        assertEquals("camphore.capability-report/1", json.getValue("schema").jsonPrimitive.content)
    }

    @Test
    fun jsonReadsBackAsTheSameReport() {
        assertEquals(report, CapabilityReport.fromJson(report.toJson()))
    }

    /** The Rust core reads the same file, so a change here must also be made in `camphore-devicepack`. */
    @Test
    fun theReportOfTheRustTestsHasThisFormat() {
        val text = checkNotNull(javaClass.getResource("/example-phone-report.json")).readText()
        assertEquals(Json.parseToJsonElement(text), Json.parseToJsonElement(CapabilityReport.fromJson(text).toJson()))
    }

    @Test
    fun missingValuesAreNullAndEmptyListsStayEmpty() {
        assertEquals(JsonNull, detailsJson["maximumResolutionStreams"])
        assertEquals(JsonArray(emptyList()), detailsJson["capabilities"])
    }

    @Test
    fun numbersThatJsonCannotHoldAreNull() {
        val lens = detailsJson.getValue("lens").jsonObject
        assertEquals(JsonNull, lens.getValue("focalLengthsMm").jsonArray[1])
        assertEquals(JsonNull, lens["minimumFocusDistanceDiopters"])
    }

    @Test
    fun aCameraThatFailedKeepsItsErrorAndTheOthersStay() {
        assertEquals(listOf("0", "5"), cameras.map { it.getValue("id").jsonPrimitive.content })
        assertEquals("it broke", cameras[1].getValue("error").jsonPrimitive.content)
        assertEquals(JsonNull, cameras[1]["details"])
    }

    @Test
    fun unknownConstantsKeepTheirNumber() {
        assertEquals("RAW", CAPABILITIES.nameOf(CameraMetadata.REQUEST_AVAILABLE_CAPABILITIES_RAW))
        assertEquals("UNKNOWN_99", CAPABILITIES.nameOf(99))
    }
}
