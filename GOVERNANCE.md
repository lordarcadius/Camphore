# Governance

How Camphore is run. The source is [section 22.4 of the PRD](docs/PRD.md#224-governance).

- **Roles:** the founder, [@lordarcadius](https://github.com/lordarcadius), is the lead maintainer. Other maintainers are invited after sustained contributions. Each device pack lists its own maintainers.
- **Decisions:** architecture decisions are recorded as [ADRs](docs/adr/README.md). Schema changes (device pack, profile, stage parameters) start as a short RFC issue. Open decisions are listed in [PROGRESS.md](PROGRESS.md#decisions).
- **Review:** one maintainer approval for most changes. Two for core, schema, security and release changes, once there is a second maintainer.
- **Versions:** the app uses semantic versioning. Each schema has its own semantic version, with migrations.
- **Releases:** alpha and beta come before stable, each with a changelog.
- **Inactive device packs:** a pack whose maintainers are gone for a long time is marked unmaintained and keeps its last status.
