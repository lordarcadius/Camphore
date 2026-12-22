package com.vipuljha.camphore.probe

import android.Manifest
import android.app.Activity
import android.content.pm.PackageManager
import android.os.Bundle
import android.util.Log
import android.widget.ScrollView
import android.widget.TextView
import com.vipuljha.camphore.camera.CameraReport
import com.vipuljha.camphore.camera.readCapabilityReport
import java.io.File
import kotlin.concurrent.thread

/** Saves the capability report to the app's files folder, where `run.sh` picks it up. */
class ProbeActivity : Activity() {
    private lateinit var status: TextView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        status = TextView(this)
        setContentView(
            ScrollView(this).apply {
                fitsSystemWindows = true
                addView(status)
            },
        )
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
            status.setText(R.string.permission_needed)
        }
    }

    private fun probe() {
        status.setText(R.string.reading)
        thread {
            val message = try {
                val cameras = saveReport().joinToString("\n", transform = ::summaryOf)
                getString(R.string.saved, REPORT_FILE, cameras)
            } catch (e: Exception) {
                Log.e(TAG, "The probe failed", e)
                getString(R.string.failed, e.toString())
            }
            runOnUiThread { status.text = message }
        }
    }

    private fun saveReport(): List<CameraReport> {
        val report = readCapabilityReport(this)
        val unfinished = File(filesDir, "$REPORT_FILE.tmp")
        unfinished.writeText(report.toJson())
        check(unfinished.renameTo(File(filesDir, REPORT_FILE))) { "Cannot save $REPORT_FILE" }
        return report.cameras
    }

    private fun summaryOf(camera: CameraReport): String =
        "${camera.id}: " + (camera.error ?: "${camera.details?.facing} ${camera.details?.lens?.focalLengthsMm} mm")

    private companion object {
        const val TAG = "CamphoreProbe"
        const val REPORT_FILE = "capability-report.json"
    }
}
