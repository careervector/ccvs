// SPDX-FileCopyrightText: 2026 Julian Y. Richard Corbet
// SPDX-License-Identifier: FSL-1.1-ALv2

//! `cvst` was renamed to [`ccvs`](https://crates.io/crates/ccvs) with version 0.1.7.
//!
//! This crate re-exports everything `ccvs` exports and gets no versions of its own after this one.
//! Replace `cvst` with `ccvs` in `Cargo.toml` and in `use` paths; nothing else changes.

#![forbid(unsafe_code)]

pub use ccvs::*;
