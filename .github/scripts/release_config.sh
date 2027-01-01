# shellcheck shell=bash disable=SC2034
# What is particular to Zenith in an automatic or prepared release.
# Sourced by release_lib.sh.

APP=Zenith
SHIPPED_CRATE=Cargo.toml
BUILD_WORKFLOW=release.yml
RELEASE_DOCS=docs/releasing.md
# The AUR packages a release updates. zenith-bar-git follows main by itself.
AUR_PACKAGES=(zenith-bar zenith-bar-bin)
VERSIONED_DOCS=()
# Changes to these never reach a package.
UNSHIPPED=(.github docs assets bench tests '*.md' deny.toml cliff.toml)
KEEP_UNRELEASED=no

release_subject() { echo "chore(release): prepare for v$1"; }

# git-cliff writes the section from the commits since the last tag. It leaves
# dependency bumps out, so a release of nothing else says what moved.
automatic_section() { # VERSION FIXES
  git cliff --unreleased --tag "v$1" --strip header | changelog_section /dev/stdin "$1"
}
prepared_section() { # VERSION UNRELEASED UPDATES
  automatic_section "$1" | trimmed
  if [ ! -s "$3" ]; then return; fi # no dependency moved
  echo
  echo "### Dependencies"
  echo
  echo "- Updated $(cat "$3")"
}
link_changelog() { :; }

# What makes a release a major one besides a breaking commit: returns 0 for yes
# and 1 for no, and anything else stops the release. BASE is the last release,
# HEAD is main. Zenith has no such rule.
also_major() { false; } # BASE
