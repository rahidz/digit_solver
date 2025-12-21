# Releasing

This project uses a tag-driven GitHub Actions workflow to produce release artifacts for:

- CLI (`telraam`)
- Desktop app (Tauri bundle)

The workflow lives at `/.github/workflows/release.yml`.

---

## Versioning

Versions are currently tracked in multiple places:

- Rust crates:
  - `crates/solver/Cargo.toml`
  - `crates/cli/Cargo.toml`
- Desktop UI:
  - `apps/desktop/package.json`
- Desktop (Tauri):
  - `apps/desktop/src-tauri/Cargo.toml`
  - `apps/desktop/src-tauri/tauri.conf.json`

Keep these in sync for now.

`CHANGELOG.md` is the human-facing summary of notable changes.

---

## Cutting a release

1) Update version numbers (see list above).
2) Update `CHANGELOG.md`:
   - move relevant items from “Unreleased” into a new version heading
   - add the release date
3) Commit the changes on `main`.
4) Create and push a version tag:

```bash
git tag v0.1.1
git push origin v0.1.1
```

5) GitHub Actions will:
   - create a **draft** GitHub Release for the tag
   - build CLI artifacts for Windows/macOS/Linux
   - build Desktop bundles for Windows/macOS/Linux
   - upload all artifacts to the draft release

When you’re happy with the assets + notes, publish the draft release in GitHub UI.

---

## Notes on code signing (optional)

Signed/notarized builds are not required for development, but are recommended for distribution.

Signing requirements are platform-specific:

- macOS: signing identity + (optionally) notarization
- Windows: code signing certificate (optional but recommended)

Tauri’s signing setup evolves over time; follow the current official docs for Tauri v2:

- https://tauri.app/

Once signing is configured locally, wire it into CI by supplying the necessary credentials as GitHub
Actions secrets and environment variables for the release workflow.

