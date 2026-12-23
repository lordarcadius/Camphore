package com.vipuljha.camphore.probe

import com.vipuljha.camphore.camera.CameraDetails
import com.vipuljha.camphore.camera.CameraReport
import com.vipuljha.camphore.camera.CapabilityReport
import com.vipuljha.camphore.camera.DeviceInfo
import com.vipuljha.camphore.camera.LensInfo
import com.vipuljha.camphore.camera.MetadataKeys
import com.vipuljha.camphore.camera.PhysicalSize
import com.vipuljha.camphore.camera.SensorArrays
import com.vipuljha.camphore.camera.SensorInfo
import com.vipuljha.camphore.camera.StreamSize
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class LensesTest {
    private fun camera(id: String, focalLength: Float, listed: Boolean = true, facing: String = "BACK", physicalIds: List<String> = emptyList()) =
        CameraReport(
            id = id,
            listed = listed,
            error = null,
            details = CameraDetails(
                physicalIds = physicalIds,
                facing = facing,
                hardwareLevel = null,
                capabilities = null,
                sensorSyncType = null,
                lens = LensInfo(listOf(focalLength), null, null, null, null),
                sensor = SensorInfo(
                    physicalSizeMm = PhysicalSize(8f, 6f),
                    orientationDegrees = null,
                    colorFilter = null,
                    timestampSource = null,
                    exposureTimeRangeNs = null,
                    isoRange = null,
                    maxAnalogIso = null,
                    maxFrameDurationNs = null,
                    binningFactor = null,
                    arrays = SensorArrays(null, null, null),
                    maximumResolutionArrays = SensorArrays(null, null, null),
                ),
                zoomRatioRange = null,
                targetFpsRanges = null,
                videoStabilizationModes = null,
                noiseReductionModes = null,
                edgeModes = null,
                dynamicRangeProfiles = null,
                streamUseCases = null,
                streams = null,
                maximumResolutionStreams = null,
                keys = MetadataKeys(emptyList(), emptyList(), emptyList(), null, null),
            ),
        )

    private fun report(vararg cameras: CameraReport) = CapabilityReport(
        device = DeviceInfo("", "", "", "", "", "", "", "", 35, "", "", ""),
        concurrentCameraIds = emptyList(),
        cameras = cameras.toList(),
    )

    private fun size(width: Int, height: Int) = StreamSize(width, height, 0, 0)

    @Test
    fun lensComesFromTheEquivalentFocalLength() {
        assertEquals(Lens.ULTRAWIDE, camera("0", 3.5f).lens)
        assertEquals(Lens.MAIN, camera("0", 5.5f).lens)
        assertEquals(Lens.TELEPHOTO, camera("0", 17f).lens)
    }

    @Test
    fun aFrontCameraIsNoRearLens() {
        assertNull(camera("1", 5.5f, facing = "FRONT").lens)
    }

    @Test
    fun aRearLogicalCameraCountsAsTheMainLens() {
        assertEquals(Lens.MAIN, camera("0", 3.5f, physicalIds = listOf("2", "3")).lens)
    }

    @Test
    fun oneWorkingCameraIsEnoughForALens() {
        val best = bestPerLens(
            listOf(
                Lens.MAIN to (Outcome.PASS to "logical camera"),
                Lens.MAIN to (Outcome.FAIL to "physical camera"),
                Lens.TELEPHOTO to (Outcome.FAIL to "no RAW"),
            ),
        )
        assertEquals(mapOf(Lens.MAIN to (Outcome.PASS to "logical camera"), Lens.TELEPHOTO to (Outcome.FAIL to "no RAW")), best)
    }

    @Test
    fun aBrokenCameraLeavesAFailedLensOpen() {
        val failed = Lens.MAIN to (Outcome.FAIL to "refused")
        val broken = Lens.MAIN to (Outcome.ERROR to "no frames")
        val inconclusive = Lens.MAIN to (Outcome.INCONCLUSIVE to "too dark")
        assertEquals(mapOf(broken), bestPerLens(listOf(broken, failed)))
        assertEquals(mapOf(inconclusive), bestPerLens(listOf(broken, inconclusive, failed)))
    }

    @Test
    fun aListedCameraIsOpenedDirectlyFirst() {
        val report = report(camera("0", 5.5f, physicalIds = listOf("2")), camera("2", 5.5f))
        assertEquals(listOf(Route("2", null), Route("0", "2")), report.routesTo("2"))
    }

    @Test
    fun aHiddenCameraIsReachedThroughItsLogicalCameraFirst() {
        val report = report(camera("0", 5.5f, physicalIds = listOf("2")), camera("2", 5.5f, listed = false))
        assertEquals(listOf(Route("0", "2"), Route("2", null)), report.routesTo("2"))
    }

    @Test
    fun onlyMetadataOfThatLensConfirmsAPhysicalStream() {
        val direct = Route("2", null)
        val physical = Route("0", "2")
        assertTrue(isLensConfirmed(physical, 5.5f, listOf(5.5f)))
        assertFalse(isLensConfirmed(physical, 17f, listOf(5.5f)))
        assertFalse(isLensConfirmed(physical, null, listOf(5.5f)))
        assertTrue(isLensConfirmed(direct, null, listOf(5.5f)))
    }

    @Test
    fun binnedSizeIsNotTheFullResolution() {
        assertEquals(size(4096, 3072), listOf(size(8192, 6144), size(4096, 3072), size(2048, 1536)).binnedSize())
        assertEquals(size(8192, 6144), listOf(size(8192, 6144)).binnedSize())
        assertNull(emptyList<StreamSize>().binnedSize())
    }

    @Test
    fun zoomStepsCoverTheWholeRange() {
        val steps = zoomSteps(0.6f, 20f)
        assertEquals(0.6f, steps.first(), 0f)
        assertEquals(20f, steps.last(), 0f)
        assertEquals(steps.sorted(), steps)
    }

    @Test
    fun aWideZoomRangeNeedsThreeLensesToPass() {
        val all = Lens.entries.toSet()
        assertEquals(Outcome.PASS, zoomVerdict(0.6f, 10f, all, emptySet()).first)
        assertEquals(Outcome.PASS, zoomVerdict(0.6f, 10f, emptySet(), setOf(2f, 6f, 15f)).first)
        assertEquals(Outcome.INCONCLUSIVE, zoomVerdict(0.6f, 10f, setOf(Lens.MAIN), setOf(6f)).first)
        assertEquals(Outcome.FAIL, zoomVerdict(1f, 10f, all, emptySet()).first)
        assertEquals(Outcome.FAIL, zoomVerdict(0.6f, 4f, all, emptySet()).first)
    }
}
