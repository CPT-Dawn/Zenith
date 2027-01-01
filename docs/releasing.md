# Releasing

A release is one push of a signed tag. The one exception is a security fix to a dependency, which [releases itself](#automatic-security-releases). `.github/workflows/release.yml` then:

1. renders the notes for that tag with git-cliff (`cliff.toml`), and tests and builds the release binary in an Arch container, packed with `.github/scripts/package_binary.sh` into `zenith-bar-X.Y.Z-x86_64.tar.gz` (plus `.sha256`),
2. for stable tags, builds both AUR packages from that commit and tarball, installs each on a clean Arch system and runs the benchmark harness's smoke test on it (`.github/scripts/start_installed.sh`),
3. attests the tarball's build provenance and publishes the GitHub Release with it, and
4. for stable `vX.Y.Z` tags, regenerates `PKGBUILD` and `.SRCINFO` for both AUR packages and pushes them:
   - `zenith-bar` from `packaging/aur/PKGBUILD`, building from the tag archive;
   - `zenith-bar-bin` from `packaging/aur-bin/PKGBUILD`, repackaging the tarball from step 1.

A third package, `zenith-bar-git`, tracks main and is not part of a release: its `pkgver()` reads the version from git at build time. `packaging/aur-git/PKGBUILD` is published by hand with the **AUR git package** workflow (`.github/workflows/aur-git.yml`): run it once to create the package and again whenever that PKGBUILD changes. With `publish` off (the default) it builds the package, runs namcap and uploads the files without pushing. Keep its `depends`, `optdepends`, `check()` and `package()` in step with `packaging/aur/PKGBUILD`.

Pre-release tags such as `v2.1.0-rc.1` produce a GitHub pre-release (with the tarball) and leave the AUR alone.

Keep the `depends` arrays of the two PKGBUILDs identical; the packaging tests fail if they drift.

## Steps

`.github/workflows/release-pr.yml` keeps a pull request open with the version and changelog done. Merge it and push the signed tag as it says. By hand:

```sh
# 1. Bump the version in Cargo.toml (no "v"), refresh the lockfile.
cargo update -p zenith-bar
# 2. Regenerate the changelog for the new tag.
git cliff --tag v2.0.0 -o CHANGELOG.md
git commit -am "chore(release): prepare for v2.0.0"
# 3. Tag and push.
git tag -s v2.0.0 -m "Zenith 2.0.0"
git push origin main v2.0.0
```

The workflow refuses a tag that doesn't match the `Cargo.toml` version.

## Automatic security releases

[`security-release.yml`](../.github/workflows/security-release.yml) releases a security fix without waiting for a maintainer. It runs after every audit of `main`, daily at least:

1. It audits the last release, as shipped. Only RustSec vulnerabilities in crates the packages contain count, and `deny.toml` can ignore one with a reason.
2. If `main` already has the fixed versions, it takes the last release, changes those crates in `Cargo.lock` to what `main` uses, and bumps the patch version. Nothing else that is unreleased on `main` goes into the packages. The commit does take `main`'s workflow files: GitHub won't let a workflow push older ones.
3. That exact commit has to pass the tests, and its packages have to install and start on a clean Arch system.
4. Then it tags the commit, publishes it like any other release, merges the tag back into `main`, and opens an issue that says what shipped.

It stands back and opens an issue when the fix needs more than `Cargo.lock`, when `main` holds a version that isn't tagged yet, or after three automatic releases in a week.

```sh
gh workflow disable security-release.yml                     # stop it (enable turns it back on)
gh workflow run security-release.yml -f undo=v2.6.1          # ship that version again as the newest
```

An undo also pauses automatic releases until the next signed one. Pin or ignore the bad update on `main` before that.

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
