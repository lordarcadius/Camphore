package com.vipuljha.camphore.probe

import android.Manifest
import android.app.Activity
import android.content.pm.ActivityInfo
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.os.Bundle
import android.util.Log
import android.view.View
import android.view.WindowManager
import android.widget.ImageView
import android.widget.ScrollView
import android.widget.TextView
import com.vipuljha.camphore.camera.CameraReport
import com.vipuljha.camphore.camera.CapabilityReport
import com.vipuljha.camphore.camera.readCapabilityReport
import java.io.File
import kotlin.concurrent.thread

/**
 * Saves the capability report, runs the stream tests and saves their results. `run.sh` copies both files.
 * - The results are saved after each test, so a crash loses one test only.
 * - Nothing catches an error outside a test, because `run.sh` notices a crash and stops waiting.
 * - The extras `tests` (for example `A1,A3`) and `ringSeconds` shorten a run during development.
 */
class ProbeActivity : Activity() {
    private lateinit var status: TextView
    private lateinit var log: ScrollView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        status = TextView(this)
        log = ScrollView(this).apply {
            fitsSystemWindows = true
            addView(status)
        }
        setContentView(log)
        if (checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) {
            probe()
        } else {
            requestPermissions(arrayOf(Manifest.permission.CAMERA), 0)
        }
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (grantResults.firstOrNull() == PackageManager.PERMISSION_GRANTED) {
            probe()
        } else {
            show(getString(R.string.permission_needed))
        }
    }

    private fun probe() {
        thread {
            show(getString(R.string.reading))
            val report = readCapabilityReport(this)
            save(REPORT_FILE, report.toJson())
            show(report.cameras.joinToString("\n", transform = ::summaryOf))
            runStreamTests(report)
            show(getString(R.string.done))
        }
    }

    private fun runStreamTests(report: CapabilityReport) {
        val ids = intent.getStringExtra("tests").orEmpty().split(',').filter { it.isNotBlank() }.toSet()
        val ringSeconds = intent.getIntExtra("ringSeconds", 300)
        val results = mutableListOf<TestResult>()
        fun save(complete: Boolean) =
            save(TESTS_FILE, StreamTestReport(device = report.device, complete = complete, results = results).toJson())

        CameraRig(this).use { rig ->
            StreamTests(this, report, rig, ringSeconds, ::showHdr).run(ids, onStart = ::show) { result ->
                results += result
                save(complete = false)
                show("${result.outcome}: ${result.reason}")
            }
        }
        save(complete = true)
    }

    private fun save(name: String, json: String) {
        val unfinished = File(filesDir, "$name.tmp")
        unfinished.writeText(json)
        check(unfinished.renameTo(File(filesDir, name))) { "Cannot save $name" }
    }

    private fun show(line: String) {
        Log.i(TAG, line)
        runOnUiThread { status.append("$line\n\n") }
    }

    /**
     * Shows [picture] in an HDR window for a few seconds. Returns how much brighter than SDR white the display gets.
     * At half brightness the display has room left, also in a bright place.
     */
    private fun showHdr(picture: Bitmap): Float {
        fun setWindow(view: View, mode: Int, brightness: Float) = runOnUiThread {
            setContentView(view)
            window.colorMode = mode
            window.attributes = window.attributes.apply { screenBrightness = brightness }
        }
        setWindow(ImageView(this).apply { setImageBitmap(picture) }, ActivityInfo.COLOR_MODE_HDR, brightness = 0.5f)
        val highest = List(40) {
            Thread.sleep(100)
            display.hdrSdrRatio
        }.max()
        setWindow(log, ActivityInfo.COLOR_MODE_DEFAULT, WindowManager.LayoutParams.BRIGHTNESS_OVERRIDE_NONE)
        return highest
    }

    private fun summaryOf(camera: CameraReport): String =
        "Camera ${camera.id}: " + (camera.error ?: "${camera.details?.facing} ${camera.lens ?: ""} ${camera.details?.lens?.focalLengthsMm} mm")

    private companion object {
        const val TAG = "CamphoreProbe"
        const val REPORT_FILE = "capability-report.json"
        const val TESTS_FILE = "stream-tests.json"
    }
}
