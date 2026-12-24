package com.vipuljha.camphore.probe

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.ColorSpace
import android.graphics.Gainmap
import android.graphics.ImageDecoder
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Shader
import android.media.Image
import android.media.MediaCodec
import android.media.MediaCodecInfo.CodecCapabilities
import android.media.MediaFormat
import android.media.MediaMuxer
import com.vipuljha.camphore.camera.StreamSize
import java.io.ByteArrayOutputStream
import java.io.File
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.math.abs

const val GAIN_MAP_RATIO = 4f

private val STILL_SIZE = StreamSize(width = 512, height = 512, minFrameDurationNs = 0, stallDurationNs = 0)
private val RAMP_STEPS = 2 * STILL_SIZE.width - 1
private const val BLACK_LEVEL = 64
private const val WHITE_LEVEL = 940
private const val NEUTRAL_CHROMA = 512
private const val TIMEOUT_US = 5_000_000L

/** A gradient with a gain map. */
fun ultraHdrPicture(): Bitmap {
    val picture = gradient(Color.BLACK, Color.LTGRAY, ColorSpace.get(ColorSpace.Named.DISPLAY_P3))
    picture.gainmap = Gainmap(gradient(Color.BLACK, Color.WHITE, ColorSpace.get(ColorSpace.Named.SRGB))).apply {
        setRatioMax(GAIN_MAP_RATIO, GAIN_MAP_RATIO, GAIN_MAP_RATIO)
        displayRatioForFullHdr = GAIN_MAP_RATIO
    }
    return picture
}

/** Writes [ultraHdrPicture] as an Ultra HDR JPEG and reads it back. */
fun ultraHdrRoundTrip(): Bitmap {
    val jpeg = ByteArrayOutputStream()
    check(ultraHdrPicture().compress(Bitmap.CompressFormat.JPEG, 95, jpeg)) { "The JPEG encoder failed" }
    return decode(ImageDecoder.createSource(ByteBuffer.wrap(jpeg.toByteArray())))
}

/** True if the gain map is not the same everywhere. */
fun Gainmap.isGradient(): Boolean = with(gainmapContents) {
    Color.green(getPixel(width - 1, height / 2)) - Color.green(getPixel(0, height / 2)) > 200
}

/**
 * Writes a 10-bit HLG ramp as a still with [codec] and reads it back.
 * Uses [file] for that, because the muxer needs one.
 */
fun tenBitRoundTrip(codec: TenBitCodec, file: File): Bitmap {
    val colorFormat = CodecCapabilities.COLOR_FormatYUVP010
    val encoder = codec.findEncoder(STILL_SIZE, colorFormat) ?: throw RefusedException("No encoder takes 10-bit pictures")
    val mediaCodec = MediaCodec.createByCodecName(encoder.name)
    val muxer = MediaMuxer(file.path, MediaMuxer.OutputFormat.MUXER_OUTPUT_HEIF)
    try {
        mediaCodec.configure(codec.hlgFormat(STILL_SIZE, encoder, colorFormat), null, null, MediaCodec.CONFIGURE_FLAG_ENCODE)
        mediaCodec.start()
        val input = mediaCodec.dequeueInputBuffer(TIMEOUT_US)
        check(input >= 0) { "The encoder takes no input" }
        val bytes = checkNotNull(mediaCodec.getInputBuffer(input)).capacity()
        checkNotNull(mediaCodec.getInputImage(input)) { "The encoder gives no input picture" }.drawRamp()
        mediaCodec.queueInputBuffer(input, 0, bytes, 0, MediaCodec.BUFFER_FLAG_END_OF_STREAM)
        mediaCodec.writeStillTo(muxer, codec.imageMime)
        muxer.stop()
    } finally {
        mediaCodec.release()
        muxer.release()
    }
    return decode(ImageDecoder.createSource(file))
}

/** True if Android decodes the picture with more than 8 bits, which it does only if the file has them. */
val Bitmap.isTenBit: Boolean get() = config == Bitmap.Config.RGBA_1010102 || config == Bitmap.Config.RGBA_F16

/** How far the picture is from the ramp that was drawn, on average and in steps of 10 bits. */
fun Bitmap.rampError(): Double {
    val picture = checkNotNull(copy(Bitmap.Config.RGBA_1010102, false)) { "Cannot convert the picture" }
    val pixels = ByteBuffer.allocate(picture.byteCount).order(ByteOrder.LITTLE_ENDIAN)
    picture.copyPixelsToBuffer(pixels)
    return listOf(height / 4, height * 3 / 4).flatMap { y ->
        (0 until width).map { x ->
            val green = pixels.getInt(y * picture.rowBytes + x * 4) shr 10 and 0x3FF
            abs(green - rampStep(x, y < height / 2) * 1023.0 / RAMP_STEPS)
        }
    }.average()
}

/** Where the ramp is at this pixel, from 0 to [RAMP_STEPS]. The lower half goes on where the upper half ends. */
private fun rampStep(x: Int, isUpperHalf: Boolean): Int = if (isUpperHalf) x else STILL_SIZE.width + x

private fun MediaCodec.writeStillTo(muxer: MediaMuxer, imageMime: String) {
    val info = MediaCodec.BufferInfo()
    var track = -1
    do {
        val index = dequeueOutputBuffer(info, TIMEOUT_US)
        check(index != MediaCodec.INFO_TRY_AGAIN_LATER) { "The encoder gives no output" }
        if (index == MediaCodec.INFO_OUTPUT_FORMAT_CHANGED) {
            val format = outputFormat
            format.setString(MediaFormat.KEY_MIME, imageMime)
            format.setInteger(MediaFormat.KEY_IS_DEFAULT, 1)
            track = muxer.addTrack(format)
            muxer.start()
        } else if (index >= 0) {
            if (info.isPicture) muxer.writeSampleData(track, checkNotNull(getOutputBuffer(index)), info)
            releaseOutputBuffer(index, false)
        }
    } while (info.flags and MediaCodec.BUFFER_FLAG_END_OF_STREAM == 0)
}

/** Fills a P010 picture with gray from black to white. */
private fun Image.drawRamp() {
    planes.forEachIndexed { i, plane ->
        val buffer = plane.buffer.order(ByteOrder.LITTLE_ENDIAN)
        val scale = if (i == 0) 1 else 2
        for (y in 0 until height / scale) {
            for (x in 0 until width / scale) {
                val gray = BLACK_LEVEL + rampStep(x, y < height / 2) * (WHITE_LEVEL - BLACK_LEVEL) / RAMP_STEPS
                val value = if (i == 0) gray else NEUTRAL_CHROMA
                buffer.putShort(y * plane.rowStride + x * plane.pixelStride, (value shl 6).toShort())
            }
        }
    }
}

private fun gradient(from: Int, to: Int, colorSpace: ColorSpace): Bitmap {
    val bitmap = Bitmap.createBitmap(STILL_SIZE.width, STILL_SIZE.height, Bitmap.Config.ARGB_8888, false, colorSpace)
    val paint = Paint().apply { shader = LinearGradient(0f, 0f, bitmap.width.toFloat(), 0f, from, to, Shader.TileMode.CLAMP) }
    Canvas(bitmap).drawPaint(paint)
    return bitmap
}

private fun decode(source: ImageDecoder.Source): Bitmap =
    ImageDecoder.decodeBitmap(source) { decoder, _, _ -> decoder.allocator = ImageDecoder.ALLOCATOR_SOFTWARE }
