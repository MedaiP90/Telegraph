# Repository setup

The repository owner does these steps one time. They need GitHub settings that no
script can change.

## 1. Get the Telegram API credentials

1. Open <https://my.telegram.org> and log in with your phone number.
2. Open **API development tools**.
3. Create an application. Keep the `api_id` and the `api_hash` private.

Telegram gives one application per phone number. The release builds contain these
values, so use credentials that belong to this project.

## 2. Add the GitHub Actions secrets

1. Open the repository, then **Settings → Secrets and variables → Actions**.
2. Select **New repository secret**.
3. Add `TELEGRAPH_API_ID` with the `api_id`.
4. Add `TELEGRAPH_API_HASH` with the `api_hash`.

Do not add them as variables. GitHub shows variables in logs.

CI needs no secrets. It builds with dummy values.

## 3. Check the Actions settings

Open **Settings → Actions → General**.

- **Actions permissions**: allow the actions of GitHub and
  `EmbarkStudios/cargo-deny-action`.
- **Workflow permissions**: **Read repository contents**. Each workflow asks for
  the extra permissions that it needs.

## 4. Protect the release tags

Open **Settings → Rules → Rulesets** and create a tag ruleset for `v*`. Let only
the maintainers create, change, or delete these tags. A `v*` tag publishes a
release and uses the secrets.

## 5. Create the builder images

The workflows must be on `main`, the default branch. GitHub starts scheduled and
manual runs only from there.

1. Merge `develop` into `main`.
2. Open **Actions → Builder images**. The push starts a run. If it did not, select
   **Run workflow** on `main`.
3. Wait for all jobs to pass. The AppImage image takes the longest time.
4. Open your GitHub profile, then **Packages**. Check that the six
   `telegraph-builder-*` packages exist.
5. For each package, open **Package settings → Manage Actions access**. Check that
   the `Telegraph` repository has the **Write** role.

The images hold no secrets. You can make the packages public. Then contributors
can use them too.

Without the images, the release workflows still work. They install everything on
each run, which takes much longer, and they show a warning.

## 6. Test the release workflow

1. Open **Actions → Pre-release → Run workflow**.
2. Select the branch `main`. Keep **dry_run** on.
3. Wait for all jobs to pass.
4. Download the `release-files` artifact. It holds the packages, the source
   archive, and `SHA256SUMS`.

A dry run creates no release and no tag.
