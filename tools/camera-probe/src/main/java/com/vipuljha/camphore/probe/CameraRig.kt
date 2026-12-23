package com.vipuljha.camphore.probe

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.ImageFormat
import android.hardware.HardwareBuffer
import android.hardware.camera2.CameraAccessException
import android.hardware.camera2.CameraCaptureSession
import android.hardware.camera2.CameraDevice
import android.hardware.camera2.CameraManager
import android.hardware.camera2.CameraMetadata
import android.hardware.camera2.CaptureFailure
import android.hardware.camera2.CaptureRequest
import android.hardware.camera2.CaptureResult
import android.hardware.camera2.TotalCaptureResult
import android.hardware.camera2.params.DynamicRangeProfiles
import android.hardware.camera2.params.OutputConfiguration
import android.hardware.camera2.params.SessionConfiguration
import android.media.Image
import android.media.ImageReader
import android.os.Handler
import android.os.HandlerThread
import android.view.Surface
import com.vipuljha.camphore.camera.StreamSize
import java.util.Collections
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ExecutionException
import java.util.concurrent.Executor
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import java.util.concurrent.TimeoutException
import java.util.concurrent.atomic.AtomicInteger

/** Camera2 with blocking calls and timeouts. Use it from one background thread. */
class CameraRig(context: Context) : AutoCloseable {
    private val manager = context.getSystemService(CameraManager::class.java)
    private val thread = HandlerThread("camera").apply { start() }
    private val handler = Handler(thread.looper)

    /** Opens the camera of [route], runs [block] and waits until the camera is closed. */
    fun <T> open(route: Route, block: OpenCamera.() -> T): T {
        val closed = CompletableFuture<Unit>()
        val device = try {
            openDevice(route.openId, closed)
        } catch (_: CameraServiceException) {
            Thread.sleep(RETRY_DELAY_MS)
            openDevice(route.openId, closed)
        }
        val camera = OpenCamera(device, route, handler)
        try {
            return camera.block()
        } finally {
            device.close()
            try {
                closed.await("Closing camera ${route.openId}")
            } finally {
                camera.releaseStreams()
            }
        }
    }

    @SuppressLint("MissingPermission")
    private fun openDevice(id: String, closed: CompletableFuture<Unit>): CameraDevice {
        val opened = CompletableFuture<CameraDevice>()
        val callback = object : CameraDevice.StateCallback() {
            override fun onOpened(camera: CameraDevice) {
                if (!opened.complete(camera)) camera.close()
            }

            override fun onDisconnected(camera: CameraDevice) {
                camera.close()
                opened.completeExceptionally(CameraServiceException("Camera $id was disconnected"))
            }

            override fun onError(camera: CameraDevice, error: Int) {
                camera.close()
                opened.completeExceptionally(CameraServiceException("Camera $id gave error $error"))
            }

            override fun onClosed(camera: CameraDevice) {
                if (opened.isDone && !opened.isCompletedExceptionally) closed.complete(Unit)
            }
        }
        try {
            manager.openCamera(id, Executor(handler::post), callback)
        } catch (e: CameraAccessException) {
            throw if (id in manager.cameraIdList) CameraServiceException(e.toString()) else RefusedException(e.toString())
        } catch (e: IllegalArgumentException) {
            throw RefusedException(e.toString())
        }
        return opened.await("Opening camera $id")
    }

    override fun close() {
        thread.quitSafely()
    }

    private companion object {
        const val RETRY_DELAY_MS = 1000L
    }
}

class CameraServiceException(message: String) : Exception(message)

/** The phone says no. That is an answer, while any other exception means that the test broke. */
class RefusedException(message: String) : Exception(message)

/** An open camera. Streams and requests use the physical camera of [route] if it has one. */
class OpenCamera(
    private val device: CameraDevice,
    private val route: Route,
    private val handler: Handler,
) {
    val failedFrames = AtomicInteger()
    val lostBuffers = AtomicInteger()

    private val executor = Executor(handler::post)
    private val allStreams = mutableListOf<Stream>()
    private var current: List<Output> = emptyList()
    private lateinit var session: CameraCaptureSession

    fun stream(
        format: Int,
        size: StreamSize,
        physicalId: String? = route.physicalId,
        maximumResolution: Boolean = false,
        held: Int = 0,
        usage: Long = HardwareBuffer.USAGE_GPU_SAMPLED_IMAGE,
        onImage: (Image) -> Unit = {},
    ): Stream = Stream(format, size, physicalId, maximumResolution, held, usage, handler, onImage).also(allStreams::add)

    /** Sends HLG frames to [surface], which belongs to the caller. */
    fun hlgOutput(surface: Surface): Output = object : Output {
        override val surface = surface

        override fun newOutput() = OutputConfiguration(surface).also { output ->
            route.physicalId?.let(output::setPhysicalCameraId)
            output.dynamicRangeProfile = DynamicRangeProfiles.HLG10
        }
    }

    /** What the phone answers for these streams, or `null` if it cannot say. */
    fun supports(vararg streams: Output): Boolean? =
        try {
            device.isSessionConfigurationSupported(configurationOf(streams.toList(), CompletableFuture()))
        } catch (_: UnsupportedOperationException) {
            null
        } catch (_: IllegalArgumentException) {
            false
        }

    /** Starts a session with [streams] in place of the current one. Returns how long that took in milliseconds. */
    fun configure(vararg streams: Output): Double {
        val configured = CompletableFuture<CameraCaptureSession>()
        val start = System.nanoTime()
        try {
            device.createCaptureSession(configurationOf(streams.toList(), configured))
        } catch (e: IllegalArgumentException) {
            throw RefusedException(e.toString())
        }
        session = configured.await("Configuring the session")
        current = streams.toList()
        return (System.nanoTime() - start) / 1e6
    }

    fun request(
        template: Int = CameraDevice.TEMPLATE_PREVIEW,
        configure: CaptureRequest.Builder.() -> Unit = {},
    ): CaptureRequest = device.createCaptureRequest(template).apply {
        current.forEach { addTarget(it.surface) }
        configure()
    }.build()

    /** Repeats [request], drops the first [skip] results and returns the next [count]. The request keeps running. */
    fun repeatRequest(request: CaptureRequest, skip: Int, count: Int): List<TotalCaptureResult> {
        val results = LinkedBlockingQueue<TotalCaptureResult>(skip + count)
        session.setSingleRepeatingRequest(request, executor, callback { results.offer(it) })
        return List(skip + count) {
            results.poll(TIMEOUT_SECONDS, TimeUnit.SECONDS) ?: error("No frame for $TIMEOUT_SECONDS seconds")
        }.drop(skip)
    }

    fun capture(request: CaptureRequest): TotalCaptureResult {
        val result = CompletableFuture<TotalCaptureResult>()
        val callback = callback(onFailure = { result.completeExceptionally(IllegalStateException("The capture failed")) }) {
            result.complete(it)
        }
        session.captureSingleRequest(request, executor, callback)
        return result.await("The capture")
    }

    fun stop() {
        session.stopRepeating()
    }

    /** The metadata of the lens this route asks for. `null` if the phone gives none for that physical camera. */
    fun TotalCaptureResult.ofLens(): CaptureResult? =
        if (route.physicalId == null) this else physicalCameraTotalResults[route.physicalId]

    /** Closes the streams on the thread that receives the images, so no image is in use at that moment. */
    fun releaseStreams() {
        val released = CompletableFuture<Unit>()
        handler.post {
            allStreams.forEach(Stream::close)
            released.complete(Unit)
        }
        released.await("Releasing the streams")
    }

    private fun configurationOf(streams: List<Output>, configured: CompletableFuture<CameraCaptureSession>) =
        SessionConfiguration(
            SessionConfiguration.SESSION_REGULAR,
            streams.map { it.newOutput() },
            executor,
            object : CameraCaptureSession.StateCallback() {
                override fun onConfigured(session: CameraCaptureSession) {
                    configured.complete(session)
                }

                override fun onConfigureFailed(session: CameraCaptureSession) {
                    configured.completeExceptionally(RefusedException("The phone refused this session"))
                }
            },
        )

    private fun callback(onFailure: () -> Unit = {}, onResult: (TotalCaptureResult) -> Unit) =
        object : CameraCaptureSession.CaptureCallback() {
            override fun onCaptureCompleted(
                session: CameraCaptureSession,
                request: CaptureRequest,
                result: TotalCaptureResult,
            ) = onResult(result)

            override fun onCaptureFailed(session: CameraCaptureSession, request: CaptureRequest, failure: CaptureFailure) {
                failedFrames.incrementAndGet()
                onFailure()
            }

            override fun onCaptureBufferLost(
                session: CameraCaptureSession,
                request: CaptureRequest,
                target: Surface,
                frameNumber: Long,
            ) {
                lostBuffers.incrementAndGet()
            }
        }
}

/** Something a session can send frames to. */
interface Output {
    val surface: Surface

    fun newOutput(): OutputConfiguration
}

/** One output stream. It keeps the last [held] images open, as a ring buffer does. [usage] is for private formats only. */
class Stream(
    private val format: Int,
    val size: StreamSize,
    private val physicalId: String?,
    private val maximumResolution: Boolean,
    private val held: Int,
    usage: Long,
    handler: Handler,
    private val onImage: (Image) -> Unit,
) : Output,
    AutoCloseable {
    private val reader = if (format == ImageFormat.PRIVATE) {
        ImageReader.newInstance(size.width, size.height, format, held + SPARE_IMAGES, usage)
    } else {
        ImageReader.newInstance(size.width, size.height, format, held + SPARE_IMAGES)
    }
    private val ring = ArrayDeque<Image>()

    override val surface: Surface = reader.surface
    val timestamps: MutableList<Long> = Collections.synchronizedList(ArrayList())

    init {
        reader.setOnImageAvailableListener(::receive, handler)
    }

    override fun newOutput() = OutputConfiguration(surface).also { output ->
        physicalId?.let(output::setPhysicalCameraId)
        if (maximumResolution) {
            output.addSensorPixelModeUsed(CameraMetadata.SENSOR_PIXEL_MODE_MAXIMUM_RESOLUTION)
        }
    }

    private fun receive(reader: ImageReader) {
        val image = reader.acquireNextImage() ?: return
        timestamps += image.timestamp
        onImage(image)
        ring.addLast(image)
        while (ring.size > held) ring.removeFirst().close()
    }

    override fun close() {
        reader.setOnImageAvailableListener(null, null)
        reader.close()
    }

    private companion object {
        const val SPARE_IMAGES = 3
    }
}

private const val TIMEOUT_SECONDS = 10L

fun <T> CompletableFuture<T>.await(what: String): T =
    try {
        orTimeout(TIMEOUT_SECONDS, TimeUnit.SECONDS).get()
    } catch (e: ExecutionException) {
        if (e.cause is TimeoutException) error("$what took more than $TIMEOUT_SECONDS seconds")
        throw e.cause ?: e
    }
