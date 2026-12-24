package com.vipuljha.camphore.probe

import android.graphics.PixelFormat
import android.hardware.HardwareBuffer
import android.media.Image
import android.media.ImageReader
import android.media.ImageWriter
import android.os.Handler
import android.os.HandlerThread
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.util.concurrent.CompletableFuture
import java.util.concurrent.TimeUnit
import kotlin.random.Random

/** Imports made-up pictures in the formats a driver can use for RAW, because not every phone accepts a RAW frame. */
@RunWith(AndroidJUnit4::class)
class VulkanImportTest {
    @Test
    fun readsSixteenBitWholeNumbers() {
        assertEquals("imported", importOf(HardwareBuffer.R_16) { it.nextInt(64, 1024) }.second)
    }

    /** Red is the low byte of a pixel, so the pixel read as 16 bits is the red value. */
    @Test
    fun readsNormalizedValues() {
        assertEquals("imported", importOf(PixelFormat.RGBA_8888) { it.nextInt(0, 256) }.second)
    }

    private fun importOf(format: Int, pixel: (Random) -> Int): Pair<Outcome, String> {
        assumeTrue("This device has no such buffer", HardwareBuffer.isSupported(WIDTH, HEIGHT, format, 1, USAGE))
        val thread = HandlerThread("images").apply { start() }
        val reader = ImageReader.Builder(WIDTH, HEIGHT).setDefaultHardwareBufferFormat(format).setUsage(USAGE).setMaxImages(2).build()
        val writer = ImageWriter.Builder(reader.surface).setHardwareBufferFormat(format).setUsage(USAGE).build()
        try {
            val arrived = CompletableFuture<Image>()
            reader.setOnImageAvailableListener({ arrived.complete(it.acquireNextImage()) }, Handler(thread.looper))
            writer.queueInputImage(writer.dequeueInputImage().also { it.fill(pixel) })
            val frame =
                arrived.get(5, TimeUnit.SECONDS).use(VulkanImport(InstrumentationRegistry.getInstrumentation().targetContext.assets)::read)
            return importVerdict(frame.match)
        } finally {
            writer.close()
            reader.close()
            thread.quitSafely()
        }
    }

    private fun Image.fill(pixel: (Random) -> Int) {
        val random = Random(1)
        val plane = planes[0]
        for (y in 0 until height) {
            for (x in 0 until width) {
                plane.buffer.putShort(y * plane.rowStride + x * plane.pixelStride, pixel(random).toShort())
            }
        }
    }

    private companion object {
        const val WIDTH = 640
        const val HEIGHT = 480
        const val USAGE = VulkanImport.USAGE or HardwareBuffer.USAGE_CPU_WRITE_OFTEN
    }
}
