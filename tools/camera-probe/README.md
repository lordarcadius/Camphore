# Camera probe

A small app that reads what every camera on a phone can do and saves it as JSON. It answers the questions in [PRD 5.1](../../docs/PRD.md#51-phase-0-probe-assumptions-to-verify) (CAL-001). It asks for the camera permission only and does not open a camera.

## Run it

You need a phone with Android 15 or later, and `adb` on your `PATH`.

1. Turn on USB debugging on the phone, connect it and unlock it.
2. Run the script. For the OnePlus 13:

   ```bash
   ./tools/camera-probe/run.sh docs/probe/oneplus13
   ```

3. If the phone asks for the camera permission, allow it.
4. Commit `docs/probe/oneplus13/capability-report.json`.

Without a folder, the script saves to `tools/camera-probe/build/report/`, which git ignores. If more than one phone is attached, set `ANDROID_SERIAL` to the one to use (`adb devices` lists them).

The script also saves Android's own camera dump to `tools/camera-probe/build/media.camera.txt`. Compare the two if the report has fewer cameras than the phone has lenses. Do not commit the dump, because it names other apps on the phone.

## The report

The data classes in [`CapabilityReport.kt`](../../camera/src/main/java/com/vipuljha/camphore/camera/CapabilityReport.kt) are the format. It has one entry for each camera ID and for each physical camera behind a logical one. `null` means the phone does not report the value.

It identifies the phone model and its software version, not the single phone. Vendor keys are listed by name only.
