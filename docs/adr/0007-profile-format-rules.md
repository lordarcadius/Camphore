# 0007: Rules for the profile format that the PRD leaves open

- **Status:** Accepted
- **Date:** 2026-12-23
- **PRD:** 8.1, 9.5, 10.2, 17.1 to 17.3, TUNE-001

## Context

PRD 17.2 shows one example of `profile.json`, and 17.3 says how strict the loader is. A schema needs more than that: which keys are required, how a minor version is written, and which values an ID can have. Device packs (DEV-001) will need the same answers.

## Decision

- **Source:** the Rust types in `core/camphore-profile` define the format. `schemas/profile.schema.json` is generated from them and committed. A test fails when the two differ.
- **Loader:** it uses the Rust types, not a JSON Schema library. One table of test cases runs through both, so that they accept the same files.
- **Version:** `camphore.profile/1` is version 1.0. A later minor version is written as `/1.1`. A minor version only adds optional keys. Everything else, such as a new value for an existing key, needs a new major version.
- **Newer minor version:** the loader leaves out unknown keys and warns about each one. It writes the profile back as the version it knows.
- **Required keys:** `schema`, `id`, `name` and `modes`. All others are optional, and `null` means the same as a missing key.
- **Repeated keys:** an error, at any depth. Most JSON readers keep the last value without a word, and so does a JSON Schema check.
- **Missing keys stay missing.** The loader fills in no defaults, because the layers of 17.1 need to know what a profile sets. A look can therefore set only its intensity.
- **IDs:** profiles, looks and device packs use lowercase letters, digits and single hyphens. An ID can then be part of a file name.
- **Range:** the schema rejects a look intensity outside 0 to 1. The loader moves it to the nearest limit and warns, as 17.3 asks.
- **`scope`:** only `full`, the one value in the PRD.

## Alternatives

- **Write the schema by hand:** the loader and the schema would drift apart, and TUNE-001 asks for a generated one.
- **Check files with a JSON Schema library in the app:** it adds about 40 crates and cannot clamp or warn.
- **Fill in defaults while loading:** simpler to use, but a layer could no longer tell "not set" from "set to the default".

## Consequences

- A change to the types shows up as a change to the schema in the same pull request.
- Stage names and `params` are not checked yet. That comes with the stage schemas (TUNE-002).
- The PRD mentions profile content that has no place in the format yet: the order of stages (8.1), the maximum HDR boost (9.5), the ISO limit (10.2), and a link from a profile to a LUT in its own `luts/` folder (17.2). Each can be added as an optional key.
