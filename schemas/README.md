# schemas

JSON Schemas for device packs, profiles and looks.

| File | Describes | Generated from |
| --- | --- | --- |
| `profile.schema.json` | `profile.json` in a tuning profile. Stage names and `params` are not checked until TUNE-002. | `core/camphore-profile` |
| `device-pack/device.schema.json` | `device.json` in a device pack | `core/camphore-devicepack` |
| `device-pack/capabilities.schema.json` | `capabilities.json` | `core/camphore-devicepack` |
| `device-pack/lens.schema.json` | `lenses/<lens>.json` | `core/camphore-devicepack` |
| `device-pack/color.schema.json` | `calibration/color/<lens>.json` | `core/camphore-devicepack` |

The other files of a device pack have no format yet.

Do not edit these files by hand. Change the Rust types and run `UPDATE_SCHEMAS=1 cargo test --workspace`. The rules of the formats are in [ADR 0007](../docs/adr/0007-profile-format-rules.md), [ADR 0008](../docs/adr/0008-device-pack-format-rules.md) and [ADR 0009](../docs/adr/0009-matching-a-phone-to-its-pack.md).

Layout: [PRD 6.2](../docs/PRD.md#62-repository-layout).
