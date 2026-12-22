package com.vipuljha.camphore.camera

import android.content.Context
import android.hardware.camera2.CameraManager
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class CapabilityReportReaderTest {
    private val context: Context = InstrumentationRegistry.getInstrumentation().targetContext

    @Test
    fun everyCameraAndPhysicalCameraIsInTheReport() {
        val manager = context.getSystemService(CameraManager::class.java)
        val listed = manager.cameraIdList.toSet()
        val physical = listed.flatMap { manager.getCameraCharacteristics(it).physicalCameraIds }.toSet()

        val cameras = readCapabilityReport(context).cameras

        assertEquals(listed, cameras.filter { it.listed }.map { it.id }.toSet())
        assertEquals(physical - listed, cameras.filterNot { it.listed }.map { it.id }.toSet())
        assertEquals(emptyList<String>(), cameras.mapNotNull { it.error })
    }

    @Test
    fun theReportOfThisDeviceReadsBackFromJson() {
        val report = readCapabilityReport(context)
        assertEquals(report, CapabilityReport.fromJson(report.toJson()))
    }
}
