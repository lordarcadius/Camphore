# 0010: Pipeline stages: names, parameters, bypass and executor

- **Status:** Accepted
- **Date:** 2026-12-24
- **PRD:** 8.1, 8.2, 17.1 to 17.3, 24.5, PIPE-001, TUNE-002

## Context

PRD 8.2 lists the stages and the kind of parameters they have, but not their names in a profile, nor ranges, defaults and units. PRD 8 gives every stage a bypass switch, and PRD 19.4 says that a mandatory stage is never skipped. It does not say which ones are mandatory. PRD 24.5 has a sketch of the Rust interfaces, whose names an ADR may change.

## Decision

**Names.** A profile knows these stages: `preProcess`, `align`, `merge`, `demosaic`, `denoise`, `whiteBalance`, `tone`, `color`, `lensCorrection`, `detail`, `portrait` and `output`. `denoise`, `tone` and `detail` are the names in PRD 17.2. Any other name is an unknown key. The instant preview is not in the list, because it has no parameters.

**Bypass.** `enabled: false` switches a stage off. The stages `preProcess`, `align`, `merge`, `demosaic`, `whiteBalance` and `output` have no `enabled`, because the next stage cannot use their input: they change what an image holds. To see a picture without stacking, use a burst of one frame.

**Parameters.**

- Each stage has a Rust type for its parameters. `schemas/stages/<stage>.schema.json` is generated from it.
- Each parameter has a description, a range, a default and a unit. The unit is in the key `x-unit`, because JSON Schema has no word for it. A parameter without a unit has `none`.
- The defaults are neutral: a stage with its defaults adds no taste. Taste is the job of profiles, and the default profile of a device pack is one.
- A value outside its range is moved to the nearest limit and reported, as PRD 17.3 asks.
- A stage gets its schema with the task that gives it its first parameter. Until then its `params` can hold anything, and the tools list them as not checked. The simple `merge`, `demosaic` and `whiteBalance` of Phase 1 have no parameters. For the first two, those of PRD 8.2 belong to the versions of Phase 2. The temperature and tint offsets of `whiteBalance` need the white points of each lens (PRD 10.3), and the pack format has no place for them yet.

**First schema: `tone`.** `exposureBias` from -3 to 3 EV, `shadowLift` from 0 to 1, and `highlightRolloff` from 0 to 1. All three have the default 0. The range of `exposureBias` is a choice, the PRD names none. So are these strengths:

- All colors of a pixel get one factor, which depends on the brightest of them, so that their ratio stays.
- `highlightRolloff`: from the knee at `1 - highlightRolloff / 2`, a Reinhard curve leads to 1. It ends where the raised exposure puts a clipped pixel, so clipped pixels stay white. It only takes back what the exposure adds: without a raised exposure it changes nothing, and a color above 1, which the color matrix can give, does not get darker.
- `shadowLift`: a factor of `1 + 3 * shadowLift * (1 - y)^8` for the brightness `y`. That is at most 2 EV, for black.

**Executor.** `core/camphore-pipeline` follows the sketch in PRD 24.5, with these differences:

- **Kinds of data:** a stage names what it takes and gives, such as `LinearMosaic` or `WorkingRgb`. One name covers the pixel format, the color space and whether it is a burst, so a wrong combination cannot be written.
- **Order:** the registry holds the stages in the order in which they run, and refuses neighbors that do not fit. A profile cannot change the order, because its format has no place for one ([ADR 0007](0007-profile-format-rules.md)).
- **`build` takes the settings of one camera mode**, not a whole profile. It adds the stage defaults as the lowest layer itself. It takes no device pack yet. A bare pack would hide whether [ADR 0009](0009-matching-a-phone-to-its-pack.md) calls it confirmed, and only then may its calibration be used.
- **Missing stages:** if a profile uses a stage that Camphore does not have yet, the others run, and the pipeline names the missing one. A capture must not fail for this.
- **Parameter schemas** are not part of the `Stage` trait. The profile loader needs them too, so they are in `core/camphore-profile`.
- **`run` returns** the image, the time of each stage and, for the stages that were asked for, a copy of their output.
- **`output` is not a stage of the executor.** `encode_jpeg` writes the finished image. The `OutputEncoder` interface of PRD 16.6 comes with the second format. A profile that sets `output` has it in the list of missing stages, because no key of it is used yet: PRD 8.2 names format, quality and color space as its parameters, but PRD 9.1 puts the color space in the settings of the app.

**What a stage can read.** The image, its parameters, and a `StageContext` as in the sketch. The context holds the data of the shot: the color filter pattern, the known defects, the black level, white level, shading map and exposure of each frame, the white balance gains, the color temperature, and the color matrices of the lens. Whoever fills it in decides whether the matrices come from a confirmed device pack or from the phone.

**What the interface cannot do yet.** These additions are known, and each comes with the task that needs it first:

- The noise of each frame (PIPE-007, PIPE-009).
- The movement between frames, which `align` finds and `merge` needs (PIPE-006, PIPE-007).
- The look of the camera mode, which the stage `color` needs (PIPE-012). Until then, the pipeline does not use it.
- A first pass over the whole image, for the global numbers of tone mapping, once stages work on tiles (PIPE-022).

Many frames in and one out, another kind of data, and another image size already work.

**Phase 1 needs a simple `merge`.** `preProcess` gives a burst and `demosaic` takes one image, so the registry needs a stage between them, also for a burst of one frame. PRD 8.6 allows a simple average. It takes only the frames with the exposure of the first one, because clipped pixels of a longer exposure would change the mean. It does not align the frames, so a handheld burst blurs. PIPE-007 replaces it with the robust merge, and PIPE-008 adds frames with other exposures.

**Clipped highlights.** `whiteBalance` divides the gains by the smallest one and then limits every color to 1. So a clipped pixel becomes white and not pink. The price is detail that a color with a high gain, or a corner made brighter by the shading map, still had above 1. Bringing it back is left for Phase 2.

**From linear to a file.** The PRD leaves these points open:

- **Colors outside Display P3 or sRGB** move toward the gray of the same luminance until red, green and blue fit. To clip each of them would change the hue.
- **Dither:** a grain of less than one step of the 8 bits, which depends only on the place of the pixel and is the same for all three colors. So equal images give equal files, and gray stays gray.
- **Encoder:** the crate `image`, without chroma subsampling. `jpeg-encoder` was the other candidate, but its license includes IJG, which is not on the list in `CONTRIBUTING.md`.

## Alternatives

- **Schemas for all stages now:** the ranges would be guesses, because they depend on the algorithm.
- **Refuse a stage without a schema:** the example in PRD 17.2 would not load.
- **Accept `enabled: false` on every stage and ignore it where it cannot work:** the user would see a switch that does nothing.
- **Pixel format and color space as two values:** closer to the words of PRD 8.1, but most pairs of them make no sense.
- **Defaults with taste:** a profile would look different after an update that changes a default.

## Consequences

- A profile with a wrong stage name or a wrong `tone` parameter is refused or corrected when it loads, not during a capture.
- A stage that gets a schema later can make a profile invalid that loaded before. Until the first release that is fine, and the format stays `camphore.profile/1`. After it, a new schema needs a new major version or a migration (TUNE-013).
- Local contrast and the curve, which PRD 8.2 also lists for `tone`, come with the rest of PIPE-011 in Phase 2.
