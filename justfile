set shell := ["bash", "-euo", "pipefail", "-c"]

version := `sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1`

# List recipes
default:
    @just --list

# Build the binaries (release)
build:
    cargo build --release -p sysnyand -p sysnyan -p sysnyan-helper

# Run the app from this checkout (release)
run: build
    ./target/release/sysnyan

# Run the app (debug build)
dev:
    cargo run -p sysnyan

# Print one meta and one sample record from the collector; writes nothing
once:
    cargo run --release -p sysnyand -- --once

# Run every test in the workspace
test:
    cargo test --workspace

# Format the code
fmt:
    cargo fmt

# Check formatting and run clippy with warnings as errors
lint:
    cargo fmt --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo clippy --workspace --all-targets --release -- -D warnings

# Fail if two copies of gpui end up in the app's dependency graph
gpui-guard:
    ! cargo tree -d --depth 0 -p sysnyan | grep -q gpui

# Everything that must pass before a commit
check: lint test gpui-guard

# The whole release, e.g. `just release 0.2.0`: checks, version bump and tag; GitHub then builds and publishes the release
release ver:
    #!/usr/bin/env bash
    set -euo pipefail
    v={{ ver }} tag=v{{ ver }} current={{ version }}
    fail() { echo "release: $*" >&2; exit 1; }
    last=$(git describe --tags --abbrev=0 --match 'v*' --exclude 'v*-*' 2>/dev/null || true)
    last=${last#v}
    last=${last:-0.0.0}

    [[ $v =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "give the version as x.y.z, e.g. just release 0.2.0"
    [[ $v != "$last" && $(printf '%s\n%s\n' "$last" "$v" | sort -V | tail -1) == "$v" ]] || fail "$v is not newer than the last release ($last)"
    [[ -n $(dist/release-notes.sh Unreleased) ]] || fail "CHANGELOG.md has nothing under ## Unreleased"
    [[ $(git branch --show-current) == main ]] || fail "switch to main first"
    [[ -z $(git status --porcelain) ]] || fail "commit or stash your changes first"
    git fetch -q origin
    [[ $(git rev-list --count HEAD..origin/main) == 0 ]] || fail "main is behind origin/main; pull first"
    ! git rev-parse -q --verify "refs/tags/$tag" >/dev/null || fail "tag $tag already exists"
    ! git ls-remote --exit-code --tags origin "$tag" >/dev/null || fail "tag $tag already exists on origin"
    gh auth status >/dev/null 2>&1 || fail "gh is not logged in; run gh auth login"

    echo "==> lint and tests"
    just check

    echo "==> version $v (last release: $last)"
    if [[ $v != "$current" ]]; then
        sed -i "0,/^version = \".*\"/s//version = \"$v\"/" Cargo.toml
        cargo update -w --offline -q
    fi
    sed -i "s/^## Unreleased$/## Unreleased\n\n## $v - $(date +%F)/" CHANGELOG.md
    git commit -qam "sysnyan $v"

    # Everything after this is public and can't be taken back.
    read -rp "Push $tag and let GitHub build and publish the release? [y/N] " answer
    if [[ $answer != [yY] ]]; then
        echo "Stopped before pushing. To undo the version commit: git reset --hard HEAD~1"
        exit 1
    fi

    echo "==> tag and push"
    git tag -a "$tag" -m "sysnyan $v"
    git push -q origin main "$tag"
    echo "Pushed $tag. GitHub is building the release: gh run list --workflow release.yml"

# Collector service status
status:
    systemctl --user --no-pager status sysnyand

# Follow the collector's log
logs:
    journalctl --user -u sysnyand -f

# Remove build output
clean:
    cargo clean
