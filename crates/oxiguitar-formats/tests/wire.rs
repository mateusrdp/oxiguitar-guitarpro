// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! Every score we can read crosses the plugin interface without loss: the
//! model, converted to the wire score, encoded, decoded and converted back,
//! equals what it was, with a bar in free time too. This is what the format
//! plugins rely on.
//!
//! Covers the public fixtures and the 50 visual references, and the
//! private corpus when `corpus/files/` holds it:
//! `cargo test --release -p oxiguitar-formats --test wire -- --nocapture`

#[path = "support/corpus.rs"]
mod corpus;
#[path = "support/pick.rs"]
mod pick;

use std::path::{Path, PathBuf};

use oxiguitar_model::wire::{from_wire, to_wire};
use oxiguitar_plugin_api::score::Score as WireScore;
use oxiguitar_plugin_api::{decode, encode};

fn files(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|d| d.filter_map(|e| Some(e.ok()?.path())).collect())
        .unwrap_or_default();
    v.retain(|p| p.is_file());
    v.sort();
    v
}

/// Reads every Guitar Pro file in `dirs` and checks each round trip.
/// Returns how many files crossed.
fn round_trip_all(dirs: &[PathBuf]) -> usize {
    let mut count = 0;
    let mut bytes_total = 0;
    for path in dirs.iter().flat_map(|d| files(d)) {
        let data = std::fs::read(&path).unwrap();
        if let Some(bytes) = cross(&path, &data) {
            bytes_total += bytes;
            count += 1;
        }
    }
    eprintln!("{count} scores crossed, {bytes_total} bytes encoded in all");
    count
}

/// One file across the interface: the bytes encoded, or `None` when it
/// doesn't read. Panics, naming the file, when the score changes, as it is
/// and with its first bar in free time.
fn cross(path: &Path, data: &[u8]) -> Option<usize> {
    let Ok(imported) = oxiguitar_formats::read(data) else {
        return None;
    };
    let mut score = imported.score;
    let mut bytes_total = 0;
    for free_time in [false, true] {
        score.master_bars[0].free_time |= free_time;
        let encoded = encode(&to_wire(&score)).unwrap();
        bytes_total += encoded.len();
        let decoded: WireScore = decode(&encoded).unwrap();
        let back = from_wire(decoded).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(
            back == score,
            "{} changed crossing the interface (free time: {free_time})",
            path.display()
        );
    }
    Some(bytes_total)
}

#[test]
fn fixtures_and_references_cross_without_loss() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
    let n = round_trip_all(&[root.join("gp"), root.join("reference")]);
    assert!(n >= 55, "only {n} fixtures read");
}

/// Every Guitar Pro file of the test corpus (`OXIGUITAR_CORPUS`, or
/// `corpus/files/`; see `support/corpus.rs`): exactly.
#[test]
fn the_corpus_crosses_without_loss() {
    let fallback = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/files");
    corpus::check(
        "guitar pro across the interface",
        &fallback,
        |path, data| {
            if !pick::is_guitar_pro(data) {
                return Ok(corpus::Outcome::NotTaken);
            }
            match cross(path, data) {
                Some(_) => Ok(corpus::Outcome::Passed),
                None => Err("doesn't read".into()),
            }
        },
    );
}
