# devices

One folder per supported device, called a device pack. Data only, no code. Empty until DEV-004.

Check a pack with `cargo run -p camphore-cli -- verify-pack devices/<id>`. For the content of the files, see the [schemas](../schemas/README.md), [ADR 0008](../docs/adr/0008-device-pack-format-rules.md) and the [example pack](../core/camphore-devicepack/tests/data/example-phone/device.json) of the tests.

Layout: [PRD 6.2](../docs/PRD.md#62-repository-layout).
