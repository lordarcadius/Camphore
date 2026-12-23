# core

Rust crates: scheduler, pipeline, profiles, device packs, DNG and the JNI bridge. Two crates exist so far:

- `camphore-jni`: the app builds it through the `cargoBuild` tasks in `app/build.gradle.kts`.
- `camphore-profile`: the model, JSON Schema and loader of `profile.json`. The app does not use it yet.

Layout: [PRD 6.2](../docs/PRD.md#62-repository-layout).
