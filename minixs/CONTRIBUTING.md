# Contributing to MiniXS

Thank you for your interest in contributing to **MiniXS**! Contributions — bug reports, logs, benchmarks, shader/GPU optimizations, documentation, and PRs — are always welcome.

## Clean-Room & Licensing Policy

MiniXS is licensed under **GPL-3.0-or-later** and is a strictly clean-room, source-only educational and interoperability research project:

- **Never** commit, upload, or link to proprietary game binaries, assets, shaders, or decryption keys.
- **Keep code, docs, commits, and PR titles title-neutral** (enforced automatically by `cargo xtask policy`).
- When porting ideas or code from GPL-3.0-compatible upstream or peer forks, always include proper attribution in `NOTICE`, `README.md`, and commit messages.

## Targeting the Right Branch

- Open pull requests against **`main`** for bug fixes, stability patches, documentation, and `v2.2.x` maintenance updates.
- Open pull requests against **`dev/v2.3`** for major architectural features and shader/GPU optimization milestones.
- Multi-commit feature/release branches are merged via regular merge commits so GitHub preserves all contributor commit attribution.

## Before Opening a Pull Request

1. **Run local checks (Gate 1):**
   ```powershell
   cargo xtask policy
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```
2. **Note shader-cache impact:** Call out in your PR description whether your change is **100% translated shader-cache compatible** or triggers a shader recompile.
3. **Include verification / test results:** Before merging, please share concise test results for your change (e.g., build/unit test output, before/after FPS/VRAM/frame-time numbers, or bug repro confirmation). If you cannot run hardware tests on the target GPU/OS, just mention it in the PR and maintainers will test before merging.

## Reporting Bugs

- Fill out the **What happened?** / **Description** section clearly — empty placeholder reports cannot be triaged and will be flagged automatically.
- Attach your `minixs-play-*.log` (from `%LOCALAPPDATA%\victory\logs\`) and `crashes.log` if applicable, plus your GPU, VRAM, driver version, OS, and MiniXS version.
- Never attach copyrighted binaries or game files.

## Credits

Every contributor — PR authors, bug/repro reporters, UX reviewers, and credited upstream/fork authors — is acknowledged in `README.md` and release notes.
