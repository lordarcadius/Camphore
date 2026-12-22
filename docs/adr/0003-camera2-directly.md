# 0003: The app uses Camera2 directly, not CameraX

- **Status:** Accepted
- **Date:** 2026-12-21
- **PRD:** 6.4, 7, risk R12

## Context

Camphore needs RAW bursts, streams from single physical lenses, manual sensor settings for every frame, and the metadata of every frame.

## Decision

The `camera` module uses Camera2 from Kotlin. It uses public APIs only: no hidden APIs, and no reflection into vendor code. The rest of the app sees interfaces such as `CameraController` and `FrameSink`, not Camera2 classes.

## Alternatives

- **CameraX:** less code and fewer device quirks to handle, but it hides the controls listed above.
- **NDK camera API:** could save a step between the camera and the native core. Phase 0 checks whether it lowers latency or copies. It would sit behind the same interface.

## Consequences

- Full control over what the phone maker allows. The probe (CAL-001) finds out what that is.
- We write session setup, error recovery and device quirks ourselves.
- CameraX is still acceptable for one case: the simple flow where another app asks for a photo.
