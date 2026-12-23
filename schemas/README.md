# schemas

JSON Schemas for device packs, profiles and looks.

| File | Describes | Generated from |
| --- | --- | --- |
| `profile.schema.json` | `profile.json` in a tuning profile. Stage names and `params` are not checked until TUNE-002. | `core/camphore-profile` |

Do not edit these files by hand. Change the Rust types and run `UPDATE_SCHEMAS=1 cargo test -p camphore-profile`. The rules of the format are in [ADR 0007](../docs/adr/0007-profile-format-rules.md).

Layout: [PRD 6.2](../docs/PRD.md#62-repository-layout).
