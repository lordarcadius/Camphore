package com.vipuljha.camphore.probe

import android.content.res.AssetManager
import android.graphics.ImageFormat
import android.hardware.HardwareBuffer
import android.media.Image

/** What the GPU read from a frame, next to what the CPU read. [info] is what the driver says about the buffer. */
class ImportedFrame(val info: String, val match: PixelMatch)

/** Gives camera frames to Vulkan through `vulkan_import.cpp`. */
class VulkanImport(assets: AssetManager) {
    private val shader = assets.open("sample.comp.spv").use { it.readBytes() }
    private val uintShader = assets.open("sample_uint.comp.spv").use { it.readBytes() }

    init {
        try {
            System.loadLibrary("vulkan_import")
        } catch (e: UnsatisfiedLinkError) {
            throw IllegalStateException(e)
        }
    }

    /** Samples [image] on the GPU and reads the same pixels on the CPU. The CPU goes first, because that waits for the camera. */
    fun read(image: Image): ImportedFrame {
        val points = samplePoints(image.width, image.height)
        val isYuv = image.format == ImageFormat.YUV_420_888
        val plane = image.planes[0]
        fun pixel(x: Int, y: Int): Int {
            val offset = y * plane.rowStride + x * plane.pixelStride
            return if (isYuv) plane.buffer.get(offset).toInt() and 0xFF else plane.buffer.getShort(offset).toInt() and 0xFFFF
        }
        val cpu = IntArray(points.size) { i -> pixel(points[i].first, points[i].second) }
        // Two columns away is the next pixel of the same color in a RAW pattern.
        val neighbors = IntArray(points.size) { i -> points[i].let { (x, y) -> pixel(if (x + 2 < image.width) x + 2 else x - 2, y) } }
        val coordinates = FloatArray(points.size * 2) { i ->
            val (x, y) = points[i / 2]
            if (i % 2 == 0) (x + 0.5f) / image.width else (y + 0.5f) / image.height
        }
        val buffer = image.hardwareBuffer ?: throw RefusedException("The frame has no hardware buffer")
        val info = arrayOf("")
        val gpu = buffer.use { sample(it, isYuv, coordinates, shader, uintShader, info) }
        return ImportedFrame(info[0], matchPixels(gpu, cpu, neighbors))
    }

    /**
     * Returns four values for each of the [points], which are texture coordinates.
     * Throws [RefusedException] if the phone says no. Writes what the driver says about the buffer into [info].
     */
    private external fun sample(
        buffer: HardwareBuffer,
        isYuv: Boolean,
        points: FloatArray,
        shader: ByteArray,
        uintShader: ByteArray,
        info: Array<String>,
    ): FloatArray

    companion object {
        const val USAGE = HardwareBuffer.USAGE_CPU_READ_OFTEN or HardwareBuffer.USAGE_GPU_SAMPLED_IMAGE
    }
}
