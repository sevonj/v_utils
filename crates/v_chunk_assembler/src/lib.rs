// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use v_types::Chunk;
use v_types::ChunkHeader;
use v_types::LightBlock;
use v_types::LightBlockRearranged;
use v_types::VolitionError;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChunkPiecesManifest {
    pub header: String,
    pub static_geom: String,
    pub lights: Option<String>,
    pub player_starts: Option<String>,
    pub mckh: String,
    pub dtnc: Option<String>,
    pub ltnc: Option<String>,
    pub mopp: Option<String>,
    pub block_22: String,
    pub block_25: String,
    /// Extra blocks keyed by type in hex ("0x04")
    #[serde(default)]
    pub extra_blocks: HashMap<String, String>,
}

pub fn break_chunk(chunk: &Chunk, out_dir: &Path) -> Result<(), VolitionError> {
    let _ = std::fs::remove_dir_all(out_dir);
    std::fs::create_dir_all(out_dir)?;
    let mut manifest = ChunkPiecesManifest::default();

    std::fs::write(out_dir.join("header.bin"), chunk.header.to_bytes())?;
    manifest.header = "header.bin".to_string();

    std::fs::write(out_dir.join("static_geom.bin"), &chunk.static_geom)?;
    manifest.static_geom = "static_geom.bin".to_string();

    if let Some(block) = &chunk.lights {
        let (lights, _) = LightBlock::from_bytes(block, 0)?;
        let handeditable = LightBlockRearranged::from(&lights);
        let toml = toml::to_string(&handeditable).unwrap();
        std::fs::write(out_dir.join("lights.toml"), toml)?;
        manifest.lights = Some("lights.toml".to_string());
    }
    if let Some(block) = &chunk.player_starts {
        std::fs::write(out_dir.join("player_starts.bin"), block)?;
        manifest.player_starts = Some("player_starts.bin".to_string());
    }
    std::fs::write(out_dir.join("block_05.mckh"), &chunk.mckh)?;
    manifest.mckh = "block_05.mckh".to_string();
    if let Some(block) = &chunk.dtnc {
        std::fs::write(out_dir.join("block_12.dtnc"), block)?;
        manifest.dtnc = Some("block_12.dtnc".to_string());
    }
    if let Some(block) = &chunk.ltnc {
        std::fs::write(out_dir.join("block_13.ltnc"), block)?;
        manifest.ltnc = Some("block_13.ltnc".to_string());
    }
    if let Some(block) = &chunk.mopp {
        std::fs::write(out_dir.join("block_16_mopp.bin"), block)?;
        manifest.mopp = Some("block_16_mopp.bin".to_string());
    }
    std::fs::write(out_dir.join("block_22.bin"), &chunk.block_22)?;
    manifest.block_22 = "block_22.bin".to_string();
    std::fs::write(out_dir.join("block_25.bin"), &chunk.block_25)?;
    manifest.block_25 = "block_25.bin".to_string();

    // Write extra blocks
    let mut extra_block_entries = Vec::new();
    for (&block_type, data) in &chunk.extra_blocks {
        let hex_key = format!("0x{:02x}", block_type);
        let filename = format!("block_{:02x}.bin", block_type);
        std::fs::write(out_dir.join(&filename), data)?;
        extra_block_entries.push((hex_key, filename));
    }
    // Sort by block type for deterministic output
    extra_block_entries.sort_by_key(|(k, _)| k.clone());
    for (key, filename) in extra_block_entries {
        manifest.extra_blocks.insert(key, filename);
    }

    let mf = toml::to_string_pretty(&manifest).unwrap();
    std::fs::write(out_dir.join("chunk.toml"), mf)?;

    Ok(())
}

pub fn assemble_chunk(
    manifest_path: &Path,
    out_file: &Path,
    verbose: bool,
) -> Result<(), VolitionError> {
    if verbose {
        println!("Reading chunk manifest from {manifest_path:?}");
    }
    let manifest =
        toml::from_str::<ChunkPiecesManifest>(&std::fs::read_to_string(manifest_path)?).unwrap();

    let input_dir = manifest_path.parent().unwrap();
    if verbose {
        println!("Directory {input_dir:?}");
    }

    let header_path = input_dir.join(&manifest.header);
    if verbose {
        println!("Reading header from {header_path:?}");
    }
    let header_bytes = std::fs::read(&header_path)?;
    let mut header = ChunkHeader::from_bytes(&header_bytes)?;

    let static_geom_path = input_dir.join(&manifest.static_geom);
    if verbose {
        println!("Reading static geom from {static_geom_path:?}");
    }
    let static_geom = std::fs::read(static_geom_path)?;

    let mckh_path = input_dir.join(&manifest.mckh);
    if verbose {
        println!("Reading mckh from {mckh_path:?}");
    }
    let mckh = std::fs::read(mckh_path)?;

    let block_22_path = input_dir.join(&manifest.block_22);
    if verbose {
        println!("Reading block 22 from {block_22_path:?}");
    }
    let block_22 = std::fs::read(block_22_path)?;

    let block_25_path = input_dir.join(&manifest.block_25);
    if verbose {
        println!("Reading block 25 from {block_25_path:?}");
    }
    let block_25 = std::fs::read(block_25_path)?;

    let mut lights = None;
    if let Some(filename) = &manifest.lights {
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading lights from {path:?}");
        }
        let toml = std::fs::read_to_string(path)?;
        let handeditable = toml::from_str::<LightBlockRearranged>(&toml).unwrap();
        let block: LightBlock = handeditable.into();
        lights = Some(block.to_bytes());
    }

    let mut player_starts = None;
    if let Some(filename) = &manifest.player_starts {
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading player starts from {path:?}");
        }
        player_starts = Some(std::fs::read(path)?);
    }

    let mut dtnc = None;
    if let Some(filename) = &manifest.dtnc {
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading dtnc from {path:?}");
        }
        dtnc = Some(std::fs::read(path)?);
    }

    let mut ltnc = None;
    if let Some(filename) = &manifest.ltnc {
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading ltnc from {path:?}");
        }
        ltnc = Some(std::fs::read(path)?);
    }

    let mut mopp = None;
    if let Some(filename) = &manifest.mopp {
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading mopp from {path:?}");
        }
        mopp = Some(std::fs::read(path)?);
    }

    let mut extra_blocks = HashMap::new();
    for (hex_key, filename) in &manifest.extra_blocks {
        let block_type =
            u32::from_str_radix(hex_key.trim_start_matches("0x"), 16).map_err(|_| {
                VolitionError::UnexpectedValue {
                    desc: "Invalid hex block type in manifest",
                    got: -1,
                }
            })?;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block {hex_key} from {path:?}");
        }
        let data = std::fs::read(path)?;
        extra_blocks.insert(block_type, data);
    }

    // Count blocks: 4 required (static_geom, mckh, block_22, block_25)
    // + optional named + extra_blocks
    let num_blocks = 4
        + lights.is_some() as usize
        + player_starts.is_some() as usize
        + dtnc.is_some() as usize
        + ltnc.is_some() as usize
        + mopp.is_some() as usize
        + extra_blocks.len();
    header.num_blocks = num_blocks as u32;

    let chunk = Chunk {
        header,
        static_geom,
        lights,
        player_starts,
        mckh,
        dtnc,
        ltnc,
        mopp,
        block_22,
        block_25,
        extra_blocks,
    };

    if verbose {
        println!("{manifest:?}");
        println!("{:?}", chunk.header);
    }
    std::fs::write(out_file, chunk.to_bytes())?;

    Ok(())
}
