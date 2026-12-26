# testdata

Reference RAW bursts and golden outputs. Do not change files here unless the task says so.

## golden/

Renders of the CPU reference, stored as JPEG. `cargo test` renders them again and compares, so a change of the pipeline that changes a photo does not go unnoticed.

| File | Input | Settings |
| --- | --- | --- |
| `invented-neutral.jpg` | Invented burst | All stages with their defaults, Display P3 |
| `invented-toned.jpg` | Invented burst | Search for broken pixels, exposure, shadows and highlights, sRGB |

The invented burst is made by [code](../tools/camphore-cli/src/golden/scene.rs) and stands in until there are bursts of a real phone (CAL-005). It says nothing about how good a photo looks.

```bash
cargo run -p camphore-cli -- golden check    # compares, --json for scripts
cargo run -p camphore-cli -- golden update   # writes the files again
```

- **Compared:** PSNR, SSIM, the color difference CIEDE2000, and the color profile, which has to be the same. The limits are in [golden.rs](../tools/camphore-cli/src/golden.rs). They accept another rounding of the last digits, nothing more.
- **If the check fails:** find out why first. Run `golden update` only if the change is intended, look at the new files, and explain the update in the pull request.

## RAW bursts

None yet. CAL-005 adds them and sets up Git LFS for large files.

Layout: [PRD 6.2](../docs/PRD.md#62-repository-layout).
