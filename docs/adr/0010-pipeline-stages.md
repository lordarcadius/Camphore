# 0010: Names, parameters and bypass of the pipeline stages

- **Status:** Proposed
- **Date:** 2026-12-24
- **PRD:** 8.1, 8.2, 17.1 to 17.3, PIPE-001, TUNE-002

## Context

PRD 8.2 lists the stages and the kind of parameters they have, but not their names in a profile, nor ranges, defaults and units. PRD 8 gives every stage a bypass switch, and PRD 19.4 says that a mandatory stage is never skipped. It does not say which ones are mandatory.

## Decision

**Names.** A profile knows these stages: `preProcess`, `align`, `merge`, `demosaic`, `denoise`, `whiteBalance`, `tone`, `color`, `lensCorrection`, `detail`, `portrait` and `output`. `denoise`, `tone` and `detail` are the names in PRD 17.2. Any other name is an unknown key. The instant preview is not in the list, because it has no parameters.

**Bypass.** `enabled: false` switches a stage off. The stages `preProcess`, `align`, `merge`, `demosaic`, `whiteBalance` and `output` have no `enabled`, because the next stage cannot use their input: they change what an image holds. To see a picture without stacking, use a burst of one frame.

**Parameters.**

- Each stage has a Rust type for its parameters. `schemas/stages/<stage>.schema.json` is generated from it.
- Each parameter has a description, a range, a default and a unit. The unit is in the key `x-unit`, because JSON Schema has no word for it. A parameter without a unit has `none`.
- The defaults are neutral: a stage with its defaults adds no taste. Taste is the job of profiles, and the default profile of a device pack is one.
- A value outside its range is moved to the nearest limit and reported, as PRD 17.3 asks.
- A stage gets its schema with the task that builds it. Until then its `params` can hold anything, and the tools list them as not checked.

**First schema: `tone`.** `exposureBias` from -3 to 3 EV, `shadowLift` from 0 to 1, and `highlightRolloff` from 0 to 1. All three have the default 0. The range of `exposureBias` is a choice, the PRD names none.

## Alternatives

- **Schemas for all stages now:** the ranges would be guesses, because they depend on the algorithm.
- **Refuse a stage without a schema:** the example in PRD 17.2 would not load.
- **Accept `enabled: false` on every stage and ignore it where it cannot work:** the user would see a switch that does nothing.
- **Defaults with taste:** a profile would look different after an update that changes a default.

## Consequences

- A profile with a wrong stage name or a wrong `tone` parameter is refused or corrected when it loads, not during a capture.
- A stage that gets a schema later can make a profile invalid that loaded before. Until the first release that is fine, and the format stays `camphore.profile/1`. After it, a new schema needs a new major version or a migration (TUNE-013).
- Local contrast and the curve, which PRD 8.2 also lists for `tone`, come with PIPE-011.
