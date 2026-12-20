#!/usr/bin/env bash
# Build one native release archive. Run from the project root.
set -euo pipefail

tag=${1:?Expected a tag such as v0.1.0}
target=${2:?Expected a Rust target triple}
if [[ ! "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]] ||
   ! grep -Fxq "version = \"${tag#v}\"" Cargo.toml; then
    echo "Expected v followed by the package version in Cargo.toml." >&2
    exit 1
fi
host=$(rustc -vV | sed -n 's/^host: //p')
if [[ "$target" != "$host" ]]; then
    echo "Expected a native $target runner, got $host." >&2
    exit 1
fi

cargo test --release --locked --target "$target"
cargo build --release --locked --target "$target"

name="pplz-$tag-$target"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/$name" dist
cp "${CARGO_TARGET_DIR:-target}/$target/release/pplz" README.md "$stage/$name/"
mkdir -p "$stage/$name/docs/assets"
cp docs/guide.md "$stage/$name/docs/"
cp docs/assets/pplz-banner.svg "$stage/$name/docs/assets/"
COPYFILE_DISABLE=1 tar -C "$stage" -czf "dist/$name.tar.gz" "$name"

# Test the executable users will actually unpack, including its mode bits.
mkdir "$stage/check"
tar -xzf "dist/$name.tar.gz" -C "$stage/check"
bin="$stage/check/$name/pplz"
[[ "$("$bin" --version)" == "pplz ${tag#v}" ]]
"$bin" help > /dev/null
"$bin" say 'release check' | grep -Fxq 'release check'

cd dist
if command -v sha256sum >/dev/null; then
    sha256sum "$name.tar.gz" > "$name.tar.gz.sha256"
else
    shasum -a 256 "$name.tar.gz" > "$name.tar.gz.sha256"
fi
cat "$name.tar.gz.sha256"
