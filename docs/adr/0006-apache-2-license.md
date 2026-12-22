# 0006: The source code is licensed under Apache-2.0

- **Status:** Accepted
- **Date:** 2026-12-22
- **PRD:** 21.4, 22.1, OQ-2

## Context

The repository is public and needs a license before others can use it or contribute. Burst photography, HDR merge and super-resolution zoom are areas with many patents.

## Decision

The source code is under [Apache-2.0](../../LICENSE). Contributors sign off their commits under the Developer Certificate of Origin. There is no contributor license agreement.

## Alternatives

- **MIT:** shorter, and usable in GPLv2-only projects. It says nothing about patents or trademarks.
- **GPL:** would stop closed-source forks. It also limits who can reuse the code.

## Consequences

- Each contributor gives a patent license for their own contribution. This does not cover patents held by anybody else.
- Anyone, including a phone maker, may ship a closed-source fork.
- The license gives no right to use the Camphore name as a trademark.
- GPL code cannot be added to the app.
- Changing the license later needs the agreement of every contributor.

The license for documentation, looks and profiles is still only proposed in PRD 22.1. This ADR does not cover it.
