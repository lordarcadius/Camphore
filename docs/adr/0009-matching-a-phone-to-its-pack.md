# 0009: How a phone finds its device pack, and what the generic pack holds

- **Status:** Accepted
- **Date:** 2026-12-24
- **PRD:** 16.2, 16.3, 20.5, DEV-003, CAP-002

## Context

PRD 16.2 says that a pack matches on the strings of `android.os.Build` and on a camera fingerprint, "a hash of camera IDs, physical IDs, sensor sizes and active array sizes". Four things are open:

- how exactly the hash is made, and where a pack keeps it
- what happens if two packs match the same phone
- what "runs conservatively" means when only the strings match
- what a generic pack can hold. [ADR 0008](0008-device-pack-format-rules.md) requires a main lens with a camera ID, and a pack for every phone cannot know that.

## Decision

**Strings.** A pack matches if one entry of `match` has the same values as the phone, letter by letter. If two packs match, the one whose entry names more values wins. Two packs that match equally well are an error, which CI finds by checking all packs together.

**Camera fingerprint.** `sha256:` and the SHA-256, in lowercase hex digits, of a text with one line for each camera of the capability report, sorted by ID:

    <ID>|<physical IDs, sorted, with commas>|<pixel array>|<active array>

For example `0|2,3,4|4096x3072|0,0,4096,3072`. The size of the pixel array stands for the sensor size, because the size in millimeters is a rounded decimal number. The details:

- IDs are sorted as text, so `10` comes before `2`. Every line ends with a line feed, the last one too.
- A size that the phone does not report is left empty.
- A camera that Android calls external is left out. Otherwise, a USB camera would change the fingerprint.
- If one camera cannot be read, the phone has no fingerprint, and a pack can only be unconfirmed.

**In the pack.** `device.json` gets an optional list `cameraFingerprints`. It is a list, because an Android update can change the cameras, and because a phone can show different cameras to different apps. The fingerprint must therefore come from Camphore and not from the probe app.

**Results.** Matching gives one of three results:

| Result | When | What Camphore uses |
| --- | --- | --- |
| Confirmed | Strings and fingerprint match | Everything in the pack |
| Unconfirmed | Only the strings match, or the pack or the phone has no fingerprint | The profiles of the pack. Lenses, capabilities and colors come from the phone, as in generic mode. The app says so. |
| Generic | No pack matches | The generic pack |

**Generic pack.** `devices/generic/` holds only what is true for every phone: `device.json` without `match`, and profiles. It cannot have `capabilities.json`, `lenses/` or `calibration/`. In generic mode, these values come from the capability report and the metadata of each frame.

**Version.** All of this goes into `camphore.device-pack/1`. No version of the app is released and no pack exists, so there is nothing to migrate.

## Alternatives

- **Refuse a pack when the fingerprint differs:** safe, but an Android update would take away the user's tuned look.
- **Use the whole pack anyway:** a lens could open the wrong camera or get the colors of another sensor.
- **Generic values for lenses and colors in the generic pack:** they would be wrong on nearly every phone, and Android reports better ones.
- **Version 1.1 for the new key:** follows the rule of ADR 0007 to the letter, but the first pack would then start with a migration.

## Consequences

- The capability report needs no new values.
- A draft pack without a fingerprint can be committed, but it stays unconfirmed until Camphore itself has run on the phone.
- The schema of `device.json` changes: `match` is required for every pack except `generic`.
- A Rust test, which CI runs, loads every folder in `devices/` with the rules of `verify-pack`, as PRD 20.5 asks, and checks that no two packs match equally well.
