# Release pplz

The [Release workflow](../.github/workflows/release.yml) tests and packages the same commit on Apple silicon macOS and x86-64 Linux. It publishes a GitHub Release with generated notes after both archives pass verification.

## Publish a version

1. Update the package version in `Cargo.toml`. Run `cargo check` to refresh `Cargo.lock`, then `make check`.
2. Review both version changes and merge the release commit into `main`.
3. In GitHub, open **Actions → Release → Run workflow**. Choose `main` and enter the version without the leading `v`, for example `0.1.0`. Run the workflow once.

Alternatively, push a matching tag such as `v0.1.0` on the release commit. Use one trigger per version. A suffix such as `-rc.1` marks the release as a pre-release automatically. The manual checkbox also allows a pre-release for a stable version.

If a build fails, inspect the failed job before retrying. If publishing fails, check GitHub for a draft and an existing tag before running again. The workflow does not overwrite published releases.

## Verify the downloads

For version `0.1.0`, the release contains these archives and a matching `.sha256` file for each.

| Platform | Archive |
| --- | --- |
| macOS on Apple silicon | `pplz-v0.1.0-aarch64-apple-darwin.tar.gz` |
| Linux on x86-64 | `pplz-v0.1.0-x86_64-unknown-linux-gnu.tar.gz` |

Download both the archive and its checksum into the same directory. For example, on an Apple silicon Mac run

```sh
shasum -a 256 -c pplz-v0.1.0-aarch64-apple-darwin.tar.gz.sha256
tar -xzf pplz-v0.1.0-aarch64-apple-darwin.tar.gz
./pplz-v0.1.0-aarch64-apple-darwin/pplz --version
```

Expect `OK` from the checksum and `pplz 0.1.0` from the binary.

## Homebrew

The [Virtual Plain tap](https://github.com/virtualplain/homebrew-tap) checks for stable releases every six hours. Its [update workflow](https://github.com/virtualplain/homebrew-tap/actions/workflows/update-formula.yml) uses GitHub’s SHA-256 digests for both archives. To update immediately, run the workflow on `main`, select `pplz` and leave the version blank.

Once the [formula](https://github.com/virtualplain/homebrew-tap/blob/main/Formula/pplz.rb) shows the new version, follow the [installation instructions](../README.md#install) and check `pplz --version`.
