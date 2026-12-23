package com.vipuljha.camphore.probe

import android.media.MediaCodec
import android.media.MediaCodecInfo
import android.media.MediaCodecInfo.CodecCapabilities
import android.media.MediaCodecInfo.CodecProfileLevel
import android.media.MediaCodecList
import android.media.MediaExtractor
import android.media.MediaFormat
import android.media.MediaMuxer
import android.os.Handler
import android.os.HandlerThread
import android.view.Surface
import com.vipuljha.camphore.camera.StreamSize
import java.io.File
import java.util.Collections
import java.util.concurrent.CompletableFuture

/** The two codecs that can hold 10-bit HLG. A still uses the same codec as a video, with [imageMime] as its track type. */
enum class TenBitCodec(val stillName: String, val videoMime: String, val imageMime: String, val profile: Int) {
    HEVC(
        "10-bit HEIC",
        MediaFormat.MIMETYPE_VIDEO_HEVC,
        MediaFormat.MIMETYPE_IMAGE_ANDROID_HEIC,
        CodecProfileLevel.HEVCProfileMain10,
    ),
    AV1(
        "10-bit AVIF",
        MediaFormat.MIMETYPE_VIDEO_AV1,
        MediaFormat.MIMETYPE_IMAGE_AVIF,
        CodecProfileLevel.AV1ProfileMain10,
    ),
    ;

    /** An encoder for 10-bit frames of this size that takes [colorFormat] as its input. */
    fun findEncoder(size: StreamSize, colorFormat: Int, fps: Double? = null): MediaCodecInfo? =
        MediaCodecList(MediaCodecList.REGULAR_CODECS).codecInfos.firstOrNull { info ->
            if (!info.isEncoder || info.supportedTypes.none { it.equals(videoMime, ignoreCase = true) }) return@firstOrNull false
            val capabilities = info.getCapabilitiesForType(videoMime)
            val video = capabilities.videoCapabilities ?: return@firstOrNull false
            capabilities.profileLevels.any { it.profile == profile } &&
                colorFormat in capabilities.colorFormats &&
                if (fps == null) {
                    video.isSizeSupported(size.width, size.height)
                } else {
                    video.areSizeAndRateSupported(size.width, size.height, fps)
                }
        }

    fun hlgFormat(size: StreamSize, encoder: MediaCodecInfo, colorFormat: Int): MediaFormat =
        MediaFormat.createVideoFormat(videoMime, size.width, size.height).apply {
            setInteger(MediaFormat.KEY_PROFILE, profile)
            setInteger(MediaFormat.KEY_COLOR_FORMAT, colorFormat)
            setInteger(MediaFormat.KEY_COLOR_STANDARD, MediaFormat.COLOR_STANDARD_BT2020)
            setInteger(MediaFormat.KEY_COLOR_TRANSFER, MediaFormat.COLOR_TRANSFER_HLG)
            setInteger(MediaFormat.KEY_COLOR_RANGE, MediaFormat.COLOR_RANGE_LIMITED)
            setInteger(MediaFormat.KEY_FRAME_RATE, 30)
            setInteger(MediaFormat.KEY_I_FRAME_INTERVAL, 1)
            val bitRates = checkNotNull(encoder.getCapabilitiesForType(videoMime).videoCapabilities).bitrateRange
            setInteger(MediaFormat.KEY_BIT_RATE, bitRates.clamp(BIT_RATE))
        }

    private companion object {
        const val BIT_RATE = 50_000_000
    }
}

/** Encodes what is drawn on [surface] as 10-bit HLG video into [file]. */
class HlgRecorder(codec: TenBitCodec, encoder: MediaCodecInfo, size: StreamSize, file: File) : AutoCloseable {
    private val thread = HandlerThread("encoder").apply { start() }
    private val mediaCodec = MediaCodec.createByCodecName(encoder.name)
    private val muxer = MediaMuxer(file.path, MediaMuxer.OutputFormat.MUXER_OUTPUT_MPEG_4)
    private val finished = CompletableFuture<Unit>()
    private var track = -1

    val timestampsNs: MutableList<Long> = Collections.synchronizedList(ArrayList())
    val surface: Surface

    init {
        try {
            mediaCodec.setCallback(Callback(), Handler(thread.looper))
            val format = codec.hlgFormat(size, encoder, CodecCapabilities.COLOR_FormatSurface)
            mediaCodec.configure(format, null, null, MediaCodec.CONFIGURE_FLAG_ENCODE)
            surface = mediaCodec.createInputSurface()
            mediaCodec.start()
        } catch (e: Exception) {
            release()
            throw e
        }
    }

    /** Waits until the last frame is in the file. The camera has to be closed before. */
    fun finish() {
        mediaCodec.signalEndOfInputStream()
        finished.await("Finishing the video")
        muxer.stop()
    }

    override fun close() {
        release()
        surface.release()
    }

    private fun release() {
        mediaCodec.release()
        muxer.release()
        thread.quitSafely()
    }

    /** An exception on the encoder thread would end the app, so it goes to [finished]. */
    private inner class Callback : MediaCodec.Callback() {
        override fun onInputBufferAvailable(codec: MediaCodec, index: Int) = Unit

        override fun onOutputFormatChanged(codec: MediaCodec, format: MediaFormat) = orFail {
            track = muxer.addTrack(format)
            muxer.start()
        }

        override fun onOutputBufferAvailable(codec: MediaCodec, index: Int, info: MediaCodec.BufferInfo) = orFail {
            if (info.isPicture) {
                muxer.writeSampleData(track, checkNotNull(codec.getOutputBuffer(index)), info)
                timestampsNs += info.presentationTimeUs * 1000
            }
            codec.releaseOutputBuffer(index, false)
            if (info.flags and MediaCodec.BUFFER_FLAG_END_OF_STREAM != 0) finished.complete(Unit)
        }

        override fun onError(codec: MediaCodec, e: MediaCodec.CodecException) {
            finished.completeExceptionally(e)
        }

        private fun orFail(block: () -> Unit) {
            try {
                block()
            } catch (e: Exception) {
                finished.completeExceptionally(e)
            }
        }
    }
}

val MediaCodec.BufferInfo.isPicture: Boolean
    get() = size > 0 && flags and MediaCodec.BUFFER_FLAG_CODEC_CONFIG == 0

/** The format of the first track of [file], as another app would read it. */
fun readFormat(file: File): MediaFormat {
    val extractor = MediaExtractor()
    try {
        extractor.setDataSource(file.path)
        return extractor.getTrackFormat(0)
    } finally {
        extractor.release()
    }
}

fun MediaFormat.intOrNull(key: String): Int? = if (containsKey(key)) getInteger(key) else null
