# Contributing to Camphore

Thanks for helping. The project is in Phase 0, so there is no working camera yet. [PROGRESS.md](PROGRESS.md) shows what is being built and what comes next.

By taking part you agree to the [code of conduct](CODE_OF_CONDUCT.md). Report security problems as described in [SECURITY.md](SECURITY.md), not in an issue.

## Before you start

- **Bug or idea:** open an [issue](https://github.com/lordarcadius/Camphore/issues/new/choose).
- **Code:** pick a requirement from [PROGRESS.md](PROGRESS.md), read its section in the [PRD](docs/PRD.md), and say in an issue that you are working on it. Keep one change to one to three requirement IDs.
- **Schema change** (device pack, profile or stage parameters): open an issue with a title that starts with `RFC:` and wait for agreement before you write code.
- **Coding agents:** the rules are in [AGENTS.md](AGENTS.md). You are responsible for what your agent writes.

## Build and check

`./scripts/setup.sh` installs what you need, see the [README](README.md#build). Run these before you open a pull request. CI runs them too:

```bash
./scripts/check.sh
./scripts/build.sh
```

If ktlint finds a wrong format, `./scripts/lint-kotlin.sh --fix` corrects it.

The code rules are in [AGENTS.md](AGENTS.md#hard-rules). They are the same for people and agents.

## Commits

Use [Conventional Commits](https://www.conventionalcommits.org/) and name the requirement IDs:

```
feat: add capability report (CAP-001)
```

### Sign-off

Every commit needs a sign-off. It says that you wrote the change, or have the right to submit it, under the project's license. The full text is the [Developer Certificate of Origin 1.1](https://developercertificate.org/). There is no contributor license agreement.

```bash
git commit -s
```

This adds a `Signed-off-by` line with the name and email from your git settings. Both become public. CI checks that every commit has the sign-off of its author. To add it to commits you already made on your branch, run `git rebase --signoff master`.

Do not copy proprietary code, and do not submit code written from it. Use published methods, and link the paper or source in the pull request.

## Dependencies

Before you add a library, tool or model:

1. Check its license. Apache-2.0, MIT and BSD are fine. GPL is not. For any other license, ask in an issue first. For Rust crates, `cargo deny --locked --workspace check` finds the ones that [deny.toml](deny.toml) does not allow, and CI runs it.
2. Add it to [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES) in the same change, with its license.
3. Check that it does not add the `INTERNET` permission, analytics or crash reporting.
4. For a Gradle library or plugin, also when only its version changes, run `./scripts/update-dependency-checksums.sh` (it needs GNU sed, as on Linux) and commit the new `gradle/verification-metadata.xml` and `app/gradle.lockfile`.

Gradle compares every file it downloads with the checksums in `gradle/verification-metadata.xml`. If the build or Android Studio stops with "Dependency verification failed" and you did not change a version, open an issue with the name of the artifact. The report of Gradle says which case it is:

- **The checksum is different:** the file on the server may have been changed. Do not update the checksums.
- **The checksum is missing:** Gradle needs a file on your computer that it does not need on Linux, where the list was made. It can be added.

## Pull requests

- Fill in the template. List what you could not test, for example because you do not have the phone.
- Add tests, and update the docs and [PROGRESS.md](PROGRESS.md) in the same pull request.
- Do not change `testdata/` or golden outputs unless that is the point of the pull request. Explain every change to them.

[GOVERNANCE.md](GOVERNANCE.md) says how many approvals a change needs. Contributions to the source code are licensed under [Apache-2.0](LICENSE).
