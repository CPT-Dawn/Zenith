# Releasing

Releases [go out by themselves](#when-a-release-goes-out), and pushing a version tag by hand makes one too. Either way, `.github/workflows/release.yml`:

1. tests and builds the release binary in an Arch container, packed with `.github/scripts/package_binary.sh` into `zenith-bar-X.Y.Z-x86_64.tar.gz` (plus `.sha256`). For a tag pushed by hand it also renders the notes with git-cliff (`cliff.toml`),
2. for stable tags, builds both AUR packages from that commit and tarball, installs each on a clean Arch system and runs the benchmark harness's smoke test on it (`.github/scripts/start_installed.sh`),
3. attests the tarball's build provenance and publishes the GitHub Release with it, and
4. for stable `vX.Y.Z` tags, regenerates `PKGBUILD` and `.SRCINFO` for both AUR packages and pushes them:
   - `zenith-bar` from `packaging/aur/PKGBUILD`, building from the tag archive;
   - `zenith-bar-bin` from `packaging/aur-bin/PKGBUILD`, repackaging the tarball from step 1.

A third package, `zenith-bar-git`, tracks main and is not part of a release: its `pkgver()` reads the version from git at build time. `packaging/aur-git/PKGBUILD` is published by hand with the **AUR git package** workflow (`.github/workflows/aur-git.yml`): run it once to create the package and again whenever that PKGBUILD changes. With `publish` off (the default) it builds the package, runs namcap and uploads the files without pushing. Keep its `depends`, `optdepends`, `check()` and `package()` in step with `packaging/aur/PKGBUILD`.

Pre-release tags such as `v2.1.0-rc.1` produce a GitHub pre-release (with the tarball) and leave the AUR alone.

Keep the `depends` arrays of the two PKGBUILDs identical; the packaging tests fail if they drift.

## When a release goes out

Releases go out by themselves. [`security-release.yml`](../.github/workflows/security-release.yml) runs after every audit of `main`, daily at least, and releases the first of these that applies:

| What | When | What is in it |
| --- | --- | --- |
| The last release has a known vulnerability, and `main` has the fix | The same day | The last release with only the vulnerable crates updated |
| The last release is tagged, but GitHub or the AUR doesn't have it | In the next run | The same commit again |
| `main` has a version that isn't tagged | At once. The owner merged the release pull request | `main` as it is |
| Something else that ships has changed | Once the last release is a week old | All of `main` |

Ordinary changes wait for a week so that AUR users get one update with all of them instead of one per merge. Changes to CI, docs, tests and dev-dependencies never cause a release. `UNSHIPPED` in [`release_config.sh`](../.github/scripts/release_config.sh) lists those paths.

Every release goes through the same steps, one release at a time:

1. The release is one commit with the new version and its [CHANGELOG.md](../CHANGELOG.md) section. git-cliff writes the section from the commits, and the updated dependencies are listed under it.
2. That exact commit has to pass the tests and the benchmark, and its packages have to install and start on a clean Arch system. If one of these fails, nothing is published and an issue asks for the owner. The next daily run tries again.
3. Then [`release.yml`](../.github/workflows/release.yml) tags the commit, publishes the tarballs with a build attestation, and updates the `zenith-bar` and `zenith-bar-bin` AUR packages.
4. [`bring_back.sh`](../.github/scripts/bring_back.sh) merges the tag into `main`.

When a run dies between two of these steps, the next one picks up there.

The version follows the commits since the last release: a breaking change (`feat!:` or a `BREAKING CHANGE:` footer) makes it a major one, a `feat:` a minor one, anything else a patch.

### The release pull request

[`release-pr.yml`](../.github/workflows/release-pr.yml) keeps a pull request open that shows the next ordinary release. Nobody has to merge it. Merging it releases that version the same day. If a security release or an undo takes that version number first, the pull request is opened again with the next one.

A major version goes out only that way. An issue assigned to the owner links the pull request, and merging it is the whole approval. Until then security fixes still go out, and everything else waits.

### Security fixes

Only RustSec vulnerabilities in crates the packages contain count, and `deny.toml` can ignore one with a reason. The release takes the last one, changes those crates in `Cargo.lock` to what `main` uses, and bumps the patch version. The commit also takes `main`'s workflow files, because GitHub won't let a workflow push older ones. When the fix needs more than `Cargo.lock`, all of `main` is released that day instead. Each crate that can be fixed is, whatever the others need, and the release notes name what stays open.

### When it stops

An issue named "A release needs you" says why and what to do, and closes once the last release is on GitHub and in the AUR. It opens when a release fails, after three automatic releases in a week, when `main`'s dependencies have a vulnerability the last release doesn't, or when someone changed the release pull request by hand.

```sh
gh workflow disable security-release.yml                     # stop every automatic release (enable turns it back on)
gh workflow run security-release.yml -f undo=v2.6.0          # ship that version again as the newest
gh workflow run security-release.yml -f now=true             # release main without waiting for the week to end
gh workflow run security-release.yml -f now=true -f dry_run=true   # build, test and install it, publish nothing
```

When an undo fails before it has published anything, an issue named "An undo needs you" says so. Nothing tries an undo again by itself and nothing closes that issue, so run the command again and close it.

An undo also pauses automatic releases, security fixes included, until the release pull request is merged after it. Revert or pin what was bad on `main` before that.

### By hand

Disable `security-release.yml` first, or it releases the new version as soon as `main` has it. Then bump `version` in `Cargo.toml`, run `cargo update -p zenith-bar` and `git cliff --tag vX.Y.Z -o CHANGELOG.md`, and commit `chore(release): prepare for vX.Y.Z`. When CI is green:

```sh
git tag -s vX.Y.Z -m "Zenith X.Y.Z"
git push origin vX.Y.Z
```

The tag starts `release.yml`. Enable `security-release.yml` again once the release is out.

The workflow refuses a tag that doesn't match the `Cargo.toml` version.

## Previewing

Run the **Release** workflow by hand (Actions → Release → Run workflow) with an existing tag and `dry_run` ticked. It uploads the release notes, the binary tarball, and each package's `PKGBUILD` and `.SRCINFO` as artifacts and publishes nothing.

Locally (Arch, needs `git-cliff`, `makepkg`, `namcap`):

```sh
.github/scripts/test_release_notes.sh
.github/scripts/test_generate_aur_files.sh --build   # builds both packages from HEAD
```

## One-time setup

The AUR push needs the repository secret `AUR_SSH_PRIVATE_KEY`: the private half of `aur-ci`, the CI key shared by every repo of yours that publishes to the AUR (an AUR key can push to every package on the account, so a key per repo would isolate nothing). The same key creates `zenith-bar-bin` on its first push.

The key lives in 1Password as the SSH Key item `aur-ci` in the `CI` vault (DotFiles ADR 0001), and `.op/github.env` maps the secret to it. GitHub's copy is never the source:

1. Create the item in the `CI` vault (New Item → SSH Key → generate Ed25519) and add its public key to the AUR account that maintains both packages (My Account → SSH Public Key, one key per line, next to the personal key).
2. From the repo, in your own shell, run `dots secrets sync` to set `AUR_SSH_PRIVATE_KEY` from the item.

To rotate, replace the key in the item, swap the public half on the AUR account, and run `dots secrets sync` again in every repo that uses it. The workflow also accepts the key base64-encoded, but the 1Password reference already gives it as OpenSSH text.

[Back to the README](../README.md)
