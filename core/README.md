# core

Rust crates: scheduler, pipeline, profiles, device packs, DNG and the JNI bridge. Five crates exist so far:

- `camphore-devicepack`: the model, JSON Schemas and loader of device packs, and the search for the pack of a phone. The app does not use it yet.
- `camphore-dng`: reads the DNG files of phones, if they are not compressed, and makes the input of the pipeline from them. It is for desktop tools and tests. Nothing uses it yet.
- `camphore-jni`: the app builds it through the `cargoBuild` tasks in `app/build.gradle.kts`.
- `camphore-pipeline`: the interface, registry and executor of the pipeline stages. It has the stages `preProcess`, `merge` (a plain mean), `demosaic` (bilinear), `whiteBalance` (to linear Rec.2020) and `tone` (only the global part), and writes the result as JPEG. The app does not use it yet.
- `camphore-profile`: the model, JSON Schema and loader of `profile.json`. The app does not use it yet.

Layout: [PRD 6.2](../docs/PRD.md#62-repository-layout).
