# 0008: Rules for the device pack format that the PRD leaves open

- **Status:** Accepted
- **Date:** 2026-12-23
- **PRD:** 9.1, 11.1, 11.4, 16.1 to 16.5, DEV-001, DEV-002, LENS-001

## Context

PRD 16.1 lists the files of a device pack, but not their content. The Phase 1 tasks need four of them: which phone it is, what it can do, its lenses, and the colors of each lens. The others hold results of calibration tools that do not exist yet.

## Decision

The rules of [ADR 0007](0007-profile-format-rules.md) apply here too: generated schemas, the way versions are written, IDs, repeated keys and `null`. In addition:

- **One version for the whole pack.** `device.json` has `schema` (`camphore.device-pack/1`). The other files have no version of their own.
- **Files with a format:** `device.json`, `capabilities.json`, `lenses/<lens>.json`, `calibration/color/<lens>.json`, and profiles, which follow ADR 0007.
- **Files without a format yet:** the other files of PRD 16.1. The loader lists them as not checked. A file that 16.1 does not name is an error.
- **Required files:** `device.json`, `capabilities.json` and `lenses/main.json`.
- **Matching strings:** each entry of `match` needs `manufacturer` and `model`. `device` and `product` can narrow it down. The values are those of `android.os.Build`.
- **Capability flags:** a missing flag means that nobody has tested it.
- **Lenses:** a lens has the Camera2 ID to open, the physical ID if there is one, and the zoom ratio at which it fills the frame. The main lens and the front camera have ratio 1.
- **Color matrices:** each lens has two, for two lights, the warmer light first. A matrix turns camera RGB after white balance into XYZ with a D50 white point, row by row. This is what Android calls the forward matrix. White has to stay white, so each row must add up to the D50 value within 0.02. That also catches a matrix with rows and columns swapped.
- **Values out of range are errors.** A profile is clamped (PRD 17.3), because it holds taste. A pack holds measurements, and a wrong one must be fixed.

## Alternatives

- **A version in each file:** files could change on their own, but a pack could then mix versions that were never tested together.
- **Formats for all files now:** they would be guesses. The calibration tools (CAL-006 to CAL-010) decide what they can measure.
- **Android's color transform (XYZ to camera RGB):** also reported by phones, but the pipeline would have to invert it and handle white balance inside it.

## Consequences

- A contributor sees every problem of a pack at once, with the file it is in.
- The task that needs another file adds its format as a new minor version.
- Not in the format yet, and added by the task in brackets: the camera fingerprint (DEV-003), `extends` (DEV-005), quirks (DEV-006), memory budgets (CAP-005), the white points for auto white balance (CTL-006), and the exposure ratio, focus map and timing of a lens (CAL-009, CAL-010).
