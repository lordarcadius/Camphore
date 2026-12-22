# camera

Camera2 layer in Kotlin: probing, sessions and the lens manager.

Today it has the capability report only: `readCapabilityReport()` reads what every camera can do and gives a `CapabilityReport`, which turns into JSON. The [camera probe](../tools/camera-probe/README.md) uses it. Sessions and the rest start with CAP-001.

Layout: [PRD 6.2](../docs/PRD.md#62-repository-layout).
