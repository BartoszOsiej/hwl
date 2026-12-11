# Contributing

HWL OS is a small, opinionated distribution. Contributions are welcome when
they respect the constraints below.

## Ground rules

- **No AUR in production.** Everything Arch does not ship goes into the
  `[hwl]` repository as a `PKGBUILD` in `hwl-pkgs/`, built and signed in CI.
- **The ISO stays under 2,048 MiB.** It is a netinstall image, not a disk image.
- **One look.** Desktop configuration is shared by all four lines; per-line
  differences are package lists, not themes.
- **Claims need evidence.** If a change says something is verified, the pull
  request must say how it was verified.

## Before you open a pull request

```bash
# site: regenerate .md twins, llms.txt and sitemap, then verify they are current
cd site && python3 tools/build-ai-pages.py && python3 tools/build-ai-pages.py --check

# installer
cargo fmt --manifest-path hwl-installer/Cargo.toml --check
cargo clippy --manifest-path hwl-installer/Cargo.toml -- -D warnings
cargo test --manifest-path hwl-installer/Cargo.toml

# packages
shellcheck hwl-pkgs/*/PKGBUILD
```

## Commit messages

One imperative sentence in the subject, then why in the body. Reference the
component (`installer:`, `site:`, `iso:`, `pkgs:`).

## Licensing

By contributing you agree your work is licensed under the MIT licence in
[LICENSE](LICENSE). Third-party packages keep their own licences.
