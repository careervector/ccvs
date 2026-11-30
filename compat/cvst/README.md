<!--
SPDX-FileCopyrightText: 2026 Julian Y. Richard Corbet
SPDX-License-Identifier: FSL-1.1-ALv2
-->

# cvst is now ccvs

The CareerVector style library was renamed from `cvst` to [`ccvs`](https://crates.io/crates/ccvs) with version 0.1.7.

This crate only re-exports `ccvs`. To move over, replace the name in `Cargo.toml` and in `use` paths:

```toml
[dependencies]
ccvs = "0.1.7"
```

Source: <https://git.corbet.ch/careervector/ccvs>
