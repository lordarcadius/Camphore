# Architecture decision records

An ADR is a short note that says what was decided, why, and what it costs. Read them before you propose a change to the stack.

| ADR | Decision | Status |
| --- | --- | --- |
| [0001](0001-rust-core.md) | The core is written in Rust | Accepted |
| [0002](0002-halide-and-vulkan-kernels.md) | Image kernels use Halide first, and Vulkan compute where Halide falls short | Accepted, choice per kernel open |
| [0003](0003-camera2-directly.md) | The app uses Camera2 directly, not CameraX | Accepted |
| [0004](0004-data-only-configuration.md) | Configuration is data, never code | Accepted |
| [0005](0005-no-network-permission.md) | The app has no network permission | Accepted for v1.0 |
| [0006](0006-apache-2-license.md) | The source code is licensed under Apache-2.0 | Accepted |
| [0007](0007-profile-format-rules.md) | Rules for the profile format that the PRD leaves open | Accepted |
| [0008](0008-device-pack-format-rules.md) | Rules for the device pack format that the PRD leaves open | Accepted |
| [0009](0009-matching-a-phone-to-its-pack.md) | How a phone finds its device pack, and what the generic pack holds | Accepted |
| [0010](0010-pipeline-stages.md) | Pipeline stages: names, parameters, bypass and executor | Proposed |

The other choices in [PRD 6.4](../PRD.md#64-technology-decisions) stand as written there. Each gets an ADR when somebody wants to change it.

## When to write one

- An open question in PRD 25.1 is decided.
- A choice in PRD 6.4 changes.
- A schema changes in a way that breaks old files.
- A public interface between modules changes.

## How

1. Copy the template below to `docs/adr/NNNN-short-title.md`, with the next free number.
2. Open a pull request with the status `Proposed`. The maintainer accepts or rejects it there.
3. When it is accepted, set the status, add it to the table above, and update the PRD and [PROGRESS.md](../../PROGRESS.md) in the same pull request.

Do not rewrite an accepted ADR to change the decision. Write a new one, and set the old one to `Replaced by NNNN`.

## Template

```markdown
# NNNN: The decision in one sentence

- **Status:** Proposed
- **Date:** YYYY-MM-DD
- **PRD:** sections and requirement IDs

## Context

What makes a decision necessary.

## Decision

What we do.

## Alternatives

What else was considered, and why it was not chosen.

## Consequences

What gets easier, what gets harder, and what would make us look at this again.
```
