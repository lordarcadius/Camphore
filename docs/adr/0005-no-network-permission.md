# 0005: The app has no network permission

- **Status:** Accepted for v1.0
- **Date:** 2026-12-21
- **PRD:** 21.1, 21.3, SEC-001

## Context

A camera app sees private things. "We do not upload your photos" is a promise that users cannot check. A missing permission is one they can.

## Decision

The app does not declare `INTERNET`. It has no analytics, no crash reporting service and no ads. A CI check on the merged manifest fails the build if a library adds the permission (SEC-001).

## Alternatives

- **Declare it and use it only for optional downloads:** would allow a profile catalog inside the app, but users would have to trust us about the rest.
- **Crash reporting that the user turns on:** useful, but it needs the permission for everybody.

## Consequences

- Profiles and device packs come in as files or through the share sheet.
- Large ML models ship in the app or as Play data packs.
- We hear about crashes only when a user exports the diagnostics and attaches them to an issue.
- Libraries that need the network cannot be used.

A hosted catalog for profiles is a question for after v1.0 (OQ-13). It would need a new ADR.
