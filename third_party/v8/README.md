# `rusty_v8` Consumer Artifacts

This package no longer builds upstream V8 from source on this branch.
Instead, it selects exact-version prebuilt artifacts for the `v8` crate and
passes them to the crate build script through:

- `RUSTY_V8_ARCHIVE`
- `RUSTY_V8_SRC_BINDING_PATH`

Current pinned crate version:

- `v8 = =146.4.0`

Artifact sources:

- Darwin, GNU Linux, and Windows archives come from the upstream
  `denoland/rusty_v8` release for the exact same crate version.
- Musl archives and binding files are expected to come from OpenAI's
  `openai/codex` release tag `rusty-v8-v<crate_version>`.

For local musl testing before that release exists, the download actions accept
these optional Bazel action env overrides:

- `CODEX_RUSTY_V8_X86_64_UNKNOWN_LINUX_MUSL_ZIP`
- `CODEX_RUSTY_V8_AARCH64_UNKNOWN_LINUX_MUSL_ZIP`

Published releases expose the raw assets directly:

- `librusty_v8_release_<target>.a.gz`
- `src_binding_release_<target>.rs`

Each optional override should point to a zip file containing:

- `librusty_v8_release_<target>.a.gz`
- `src_binding_release_<target>.rs`

The archive and binding file must always match the exact resolved `v8` crate
version in `codex-rs/Cargo.lock`.
