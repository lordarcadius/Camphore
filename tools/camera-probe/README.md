# Camera probe

A small app that finds out what the cameras of a phone can do for an app like Camphore. It answers questions A1 to A11 and A13 of [PRD 5.1](../../docs/PRD.md#51-phase-0-probe-assumptions-to-verify) (CAL-001) and saves the answers as JSON. It asks for the camera permission only. It keeps no pictures or videos: A10 and A11 write short test files and delete them right away.

## Run it

You need a phone with Android 15 or later, and `adb` on your `PATH`.

1. Turn on USB debugging on the phone, connect it and unlock it.
2. Prop the phone up so that it cannot move. Point the rear cameras at a bright scene with detail, a few metres away, for example a bookshelf in daylight. In a dark or close scene the phone may refuse to use its telephoto lens.
3. Run the script. For the OnePlus 13:

   ```bash
   ./tools/camera-probe/run.sh docs/probe/oneplus13
   ```

4. If the phone asks for the camera permission, allow it. Leave the phone and its power button alone until the script ends, because Android stops the camera when the screen goes off. That takes about ten minutes, five of them for A9.
5. Commit both JSON files.

Without a folder, the script saves to `tools/camera-probe/build/report/`, which git ignores. If more than one phone is attached, set `ANDROID_SERIAL` to the one to use (`adb devices` lists them).

To repeat single tests, name them: `TESTS=A2,A8 ./tools/camera-probe/run.sh`. The new file has only those results, so save it to another folder than the full run. `RING_SECONDS=20` shortens A9, but then A9 cannot pass.

The script also saves Android's own camera dump to `tools/camera-probe/build/media.camera.txt`. Compare the two if the report has fewer cameras than the phone has lenses. Do not commit the dump, because it names other apps on the phone.

## What it saves

**`capability-report.json`** is what each camera says it can do, without opening it. The format is in [`CapabilityReport.kt`](../../camera/src/main/java/com/vipuljha/camphore/camera/CapabilityReport.kt). It has one entry for each camera ID and for each physical camera behind a logical one. `null` means the phone does not report the value.

**`stream-tests.json`** is what the cameras did. The format is in [`StreamTestReport.kt`](src/main/java/com/vipuljha/camphore/probe/StreamTestReport.kt). Each question has an outcome, a reason and the numbers behind it:

| Outcome | Meaning |
| --- | --- |
| `PASS`, `FAIL` | The phone meets the criteria below, or it does not |
| `INCONCLUSIVE` | The test ran, but the numbers do not allow an answer. The reason says why, for example a dark scene or a short run. |
| `ERROR` | The test broke, for example because a camera stopped answering. Look at `error` in the data and run it again. |

In the data, `refused` means that the phone said no, and `error` means that the measurement broke.

All cameras are measured, but the outcome looks at the rear lenses only. The PRD gives no exact limit for some criteria. Those limits are marked with a star. They are a first guess, so look at the numbers before you decide a gate on a close result.

| Test | Passes when |
| --- | --- |
| A1 | Ultrawide, main and telephoto each give frames, opened directly or as a physical stream of a logical camera, and the metadata has the focal length of that lens. Without that proof the result is inconclusive. |
| A2 | One rear camera has a zoom range from 0.7 or less to 6 or more, and the sweep reaches three lenses |
| A3 | Two rear physical cameras stream together, with sensor timestamps at most 5 ms apart* |
| A4 | All three rear lenses have the RAW capability and a RAW size |
| A5 | The main lens gives a RAW frame of at least 40 MP* with exposure and noise metadata |
| A6 | Exposure time and ISO are within 5%* of the request, and a longer exposure gives a brighter picture. The data also has the frame duration. |
| A7 | Noise profile, shading map, black and white level, color matrices, color filter and neutral point are present and plausible |
| A8 | With the mode off, noise is higher, and with it on, edges are stronger, both by at least 10%* |
| SESSIONS | A rear camera accepts preview, analysis and RAW in one session (PRD 7.2). The data has the other combinations. |
| A9 | RAW and preview run together for 300 seconds at 29 fps* or more, with no dropped frame and no early stop, and the thermal status stays below severe* |
| A10 | An Ultra HDR JPEG and a 10-bit HEIC or AVIF come back right after encoding, and the display gets brighter for an HDR window |
| A11 | The main camera records 5 seconds* of 10-bit HLG as HEVC at 29 fps* or more, and the metadata confirms at least one video stabilization mode. It starts with the largest 16:9 size up to 4K, and tries smaller ones down to 720p until one passes. The data also has OIS and the other cameras. |
| A13 | A RAW and a YUV frame of every rear lens in the list are imported into Vulkan as they are, and the GPU reads the same values as the CPU at 99%* of 1,024 points. A picture without detail gives `INCONCLUSIVE`. |

A lens is ultrawide below 20 mm, telephoto above 50 mm and main in between, as 35 mm equivalents*. A logical rear camera counts as the main lens. If more than one camera ID reaches a lens, the best result counts. If one way to reach a camera does not work, A5 to A9 try the next one. A9 takes minutes, so it stops at the first main camera that runs to the end, even if the result is `FAIL`. A6, A7 and A8 need every rear lens in the phone's camera list to pass, and name the lenses that are not in it.

What A10, A11 and A13 do not show:

- The display test shows that the display can do HDR, not that one file looks right. A 10-bit file that Android's own decoder does not open as HLG gives `INCONCLUSIVE`. Android 15 does that on the emulator even with a file that has the right tag.
- The metadata says that a stabilization mode is on, not how well it works.
- A11 sends the camera straight to the encoder. The GPU path of PRD 14 is the video spike (E0.5).
- A13 uses frames that both the CPU and the GPU may read, and samples them in a compute shader. A `FAIL` for RAW means one copy per frame, which is the fallback in the PRD. It runs last, because a graphics driver that crashes ends the app.

Some phones have cameras that are not in the list Android gives to apps. A1 tries the IDs 0 to 127 and names those that work. They never make a test pass. Whether Camphore may use them is a decision for the maintainer.

The files identify the phone model and its software version, not the single phone. Vendor keys are listed by name only, and calibration data only as present or missing.

## Tests

`./gradlew :tools:camera-probe:testDebugUnitTest` checks the calculations behind the outcomes. `./gradlew :tools:camera-probe:connectedDebugAndroidTest` checks the Vulkan import with made-up pictures on an attached device. The test for 16-bit whole numbers, a form that a driver can use for RAW, is skipped on a device that has no such buffer.
