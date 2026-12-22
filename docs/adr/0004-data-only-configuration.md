# 0004: Configuration is data, never code

- **Status:** Accepted
- **Date:** 2026-12-21
- **PRD:** 4.3, 6.4, 16, 17, 21.2, 21.3, risk R7

## Context

People will share device packs, tuning profiles and looks as files. A shared file must not be able to run code on somebody's phone. Google Play also does not allow apps to download executable code.

## Decision

- Device packs, profiles, looks, quirks and settings are JSON files, checked against a JSON Schema before use.
- Lookup tables (`.cube`) and ML models are separate binary data files.
- A quirk picks from a fixed list of workarounds. It cannot describe a new one.
- Everything that runs (native libraries, shaders, kernels) ships inside the app.

## Alternatives

- **A scripting language in profiles:** more flexible, but unsafe to share and against Play policy.
- **A binary format such as Protocol Buffers:** smaller and faster to read, but hard to review in a pull request and to edit by hand.

## Consequences

- Anyone can read, compare and review a pack or a profile. CI can check it.
- A new kind of behavior needs a new app version, not only a new file.
- Every schema has a version. A breaking change needs a migration.
- Parsers handle files from strangers, so they are hardened and fuzzed (SEC-003).
