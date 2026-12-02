# How to publish a release

Do [setup.md](setup.md) first.

| Kind | Tag | Workflow | GitHub Release |
|---|---|---|---|
| Pre-release | `v1.2.3-beta.1` (with a suffix) | `prerelease.yml` | Marked as pre-release |
| Release | `v1.2.3` (no suffix) | `release.yml` | Marked as latest |

A suffix has only letters, digits, and dots: `-alpha.1`, `-beta.2`, `-rc.1`.

## 1. Prepare the version

1. In `meson.build`, set `version` to the new version, without `v`.
2. In `Cargo.toml`, set the same value in `[workspace.package]`.
3. Run `cargo update --workspace` to update `Cargo.lock`.
4. In `data/io.github.MedaiP90.Telegraph.metainfo.xml`, set the newest
   `<release>`: the same `version`, today's `date`, and
   `type="development"` for a pre-release or `type="stable"` for a release.
5. Write the release notes in its `<description>`. Use only `<p>` and
   `<ul><li>`.
6. Run `po/update-pot.sh` and complete the `de`, `es`, `fr`, and `it`
   translations.

## 2. Check

```sh
scripts/ci/version.sh
scripts/release-notes.py <version>
po/check-translations.sh
```

## 3. Merge

Commit the changes and push the branch. **Wait for CI to pass, then merge into
`main`.** CI runs again on `main`, but not in the release workflows. Tag only a
commit that passed CI.

If the dependencies, the package scripts, or the Rust version changed, wait for
the **Builder images** workflow to pass too.

## 4. Test (optional)

Run **Actions → Pre-release** (or **Release**) on `main` with **dry_run** on.

## 5. Tag and push

```sh
git switch main
git pull
git tag -a v<version> -m "Telegraph <version>"
git push origin v<version>
```

**The tag push publishes the release.** There is no second confirmation.

The workflow stops when the tag and the Meson version differ, or when the version
has no release notes.

## 6. Check the result

1. Open **Releases**. Check the pre-release or latest mark and the notes.
2. Check that these files are there: one AppImage and its `.zsync` file, one
   `.deb`, three `.rpm` files (two Fedora, one openSUSE), one
   `.pkg.tar.zst`, one `.tar.xz` source archive, and `SHA256SUMS`.

GitHub does not allow `~` in file names. The workflow changes it to `.`, for
example `telegraph_1.2.3.beta.1_amd64.deb`. The version inside the package does
not change.

## If a run fails

- Nothing is published until all builds and smoke tests pass.
- For a temporary fault, select **Re-run failed jobs**.
- For a fault in the source, delete the tag, fix the fault, and tag again:
  `git push --delete origin v<version>` and `git tag -d v<version>`.
- Do not reuse the version of a published release.

## Build the source archive

The archive holds all crates in `vendor/`. The build still downloads the prebuilt
TDLib. Keep the build folder inside the source folder, so that Cargo finds
`.cargo/config.toml`:

```sh
meson setup _build --buildtype=release
meson compile -C _build
```
