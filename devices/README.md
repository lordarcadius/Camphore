# devices

One folder per supported device, called a device pack. Data only, no code. The folder `generic` is for every phone that has no pack of its own. It has no profile yet, because the parameters of the stages are not defined (TUNE-002). The first pack of a real phone comes with DEV-004.

Check a pack with `cargo run -p camphore-cli -- verify-pack devices/<id>`. For the content of the files, see the [schemas](../schemas/README.md), [ADR 0008](../docs/adr/0008-device-pack-format-rules.md), [ADR 0009](../docs/adr/0009-matching-a-phone-to-its-pack.md) and the [example pack](../core/camphore-devicepack/tests/data/example-phone/device.json) of the tests. `cargo test -p camphore-devicepack` checks all packs in this folder together.

Layout: [PRD 6.2](../docs/PRD.md#62-repository-layout).
