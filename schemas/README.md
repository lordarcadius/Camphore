# schemas

JSON Schemas for device packs, profiles and looks.

| File | Describes | Generated from |
| --- | --- | --- |
| `profile.schema.json` | `profile.json` in a tuning profile | `core/camphore-profile` |
| `stages/<stage>.schema.json` | The `params` of one pipeline stage, with range, default, unit and description. Only `preProcess` and `tone` exist so far. The `params` of the other stages are not checked. | `core/camphore-profile` |
| `device-pack/device.schema.json` | `device.json` in a device pack | `core/camphore-devicepack` |
| `device-pack/capabilities.schema.json` | `capabilities.json` | `core/camphore-devicepack` |
| `device-pack/lens.schema.json` | `lenses/<lens>.json` | `core/camphore-devicepack` |
| `device-pack/color.schema.json` | `calibration/color/<lens>.json` | `core/camphore-devicepack` |

The other files of a device pack have no format yet.

Do not edit these files by hand. Change the Rust types and run `UPDATE_SCHEMAS=1 cargo test --workspace`. The rules of the formats are in [ADR 0007](../docs/adr/0007-profile-format-rules.md), [ADR 0008](../docs/adr/0008-device-pack-format-rules.md), [ADR 0009](../docs/adr/0009-matching-a-phone-to-its-pack.md) and [ADR 0010](../docs/adr/0010-pipeline-stages.md).

Layout: [PRD 6.2](../docs/PRD.md#62-repository-layout).
