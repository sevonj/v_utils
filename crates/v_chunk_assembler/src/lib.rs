// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use serde::{Deserialize, Serialize};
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
    pub block_04: Option<String>,
    pub mckh: String,
    pub block_06: Option<String>,
    pub block_07: Option<String>,
    pub block_08: Option<String>,
    pub block_09: Option<String>,
    pub block_0a: Option<String>,
    pub block_0b: Option<String>,
    pub block_0c: Option<String>,
    pub block_0d: Option<String>,
    pub block_0e: Option<String>,
    pub block_0f: Option<String>,
    pub block_10: Option<String>,
    pub block_11: Option<String>,
    pub dtnc: Option<String>,
    pub ltnc: Option<String>,
    pub block_14: Option<String>,
    pub block_15: Option<String>,
    pub mopp: Option<String>,
    pub block_17: Option<String>,
    pub block_18: Option<String>,
    pub block_1a: Option<String>,
    pub block_1b: Option<String>,
    pub block_1c: Option<String>,
    pub block_1e: Option<String>,
    pub block_1f: Option<String>,
    pub block_20: Option<String>,
    pub block_21: Option<String>,
    pub block_22: String,
    pub block_23: Option<String>,
    pub block_24: Option<String>,
    pub block_25: String,
    pub block_26: Option<String>,
}

pub fn break_chunk(chunk: &Chunk, out_dir: &Path) -> Result<(), VolitionError> {
    let _ = std::fs::remove_dir_all(out_dir);
    std::fs::create_dir_all(out_dir)?;
    let mut manifest = ChunkPiecesManifest::default();

    std::fs::write(out_dir.join("header.bin"), chunk.header.to_le_bytes())?;
    manifest.header = "header.bin".to_string();

    std::fs::write(out_dir.join("static_geom.bin"), &chunk.static_geom)?;
    manifest.static_geom = "static_geom.bin".to_string();

    if let Some(block) = &chunk.lights {
        let lights = LightBlock::from_data(block, &mut 0)?;
        let handeditable = LightBlockRearranged::from(&lights);
        let toml = toml::to_string(&handeditable).unwrap();
        std::fs::write(out_dir.join("lights.toml"), toml)?;
        manifest.lights = Some("lights.toml".to_string());
    }
    if let Some(block) = &chunk.player_starts {
        std::fs::write(out_dir.join("player_starts.bin"), block)?;
        manifest.player_starts = Some("player_starts.bin".to_string());
    }
    if let Some(block) = &chunk.block_04 {
        std::fs::write(out_dir.join("block_04.bin"), block)?;
        manifest.block_04 = Some("block_04.bin".to_string());
    }
    std::fs::write(out_dir.join("block_05.mckh"), &chunk.mckh)?;
    manifest.mckh = "block_05.mckh".to_string();
    if let Some(block) = &chunk.block_06 {
        std::fs::write(out_dir.join("block_06.bin"), block)?;
        manifest.block_06 = Some("block_06.bin".to_string());
    }
    if let Some(block) = &chunk.block_07 {
        std::fs::write(out_dir.join("block_07.bin"), block)?;
        manifest.block_07 = Some("block_07.bin".to_string());
    }
    if let Some(block) = &chunk.block_08 {
        std::fs::write(out_dir.join("block_08.bin"), block)?;
        manifest.block_08 = Some("block_08.bin".to_string());
    }
    if let Some(block) = &chunk.block_09 {
        std::fs::write(out_dir.join("block_09.bin"), block)?;
        manifest.block_09 = Some("block_09.bin".to_string());
    }
    if let Some(block) = &chunk.block_0a {
        std::fs::write(out_dir.join("block_0a.bin"), block)?;
        manifest.block_0a = Some("block_0a.bin".to_string());
    }
    if let Some(block) = &chunk.block_0b {
        std::fs::write(out_dir.join("block_0b.bin"), block)?;
        manifest.block_0b = Some("block_0b.bin".to_string());
    }
    if let Some(block) = &chunk.block_0c {
        std::fs::write(out_dir.join("block_0c.bin"), block)?;
        manifest.block_0c = Some("block_0c.bin".to_string());
    }
    if let Some(block) = &chunk.block_0d {
        std::fs::write(out_dir.join("block_0d.bin"), block)?;
        manifest.block_0d = Some("block_0d.bin".to_string());
    }
    if let Some(block) = &chunk.block_0e {
        std::fs::write(out_dir.join("block_0e.bin"), block)?;
        manifest.block_0e = Some("block_0e.bin".to_string());
    }
    if let Some(block) = &chunk.block_0f {
        std::fs::write(out_dir.join("block_0f.bin"), block)?;
        manifest.block_0f = Some("block_0f.bin".to_string());
    }
    if let Some(block) = &chunk.block_10 {
        std::fs::write(out_dir.join("block_10.bin"), block)?;
        manifest.block_10 = Some("block_10.bin".to_string());
    }
    if let Some(block) = &chunk.block_11 {
        std::fs::write(out_dir.join("block_11.bin"), block)?;
        manifest.block_11 = Some("block_11.bin".to_string());
    }
    if let Some(block) = &chunk.dtnc {
        std::fs::write(out_dir.join("block_12.dtnc"), block)?;
        manifest.dtnc = Some("block_12.dtnc".to_string());
    }
    if let Some(block) = &chunk.ltnc {
        std::fs::write(out_dir.join("block_13.ltnc"), block)?;
        manifest.ltnc = Some("block_13.ltnc".to_string());
    }
    if let Some(block) = &chunk.block_14 {
        std::fs::write(out_dir.join("block_14.bin"), block)?;
        manifest.block_14 = Some("block_14.bin".to_string());
    }
    if let Some(block) = &chunk.block_15 {
        std::fs::write(out_dir.join("block_15.bin"), block)?;
        manifest.block_15 = Some("block_15.bin".to_string());
    }
    if let Some(block) = &chunk.mopp {
        std::fs::write(out_dir.join("block_16_mopp.bin"), block)?;
        manifest.mopp = Some("block_16_mopp.bin".to_string());
    }
    if let Some(block) = &chunk.block_17 {
        std::fs::write(out_dir.join("block_17.bin"), block)?;
        manifest.block_17 = Some("block_17.bin".to_string());
    }
    if let Some(block) = &chunk.block_18 {
        std::fs::write(out_dir.join("block_18.bin"), block)?;
        manifest.block_18 = Some("block_18.bin".to_string());
    }
    if let Some(block) = &chunk.block_1a {
        std::fs::write(out_dir.join("block_1a.bin"), block)?;
        manifest.block_1a = Some("block_1a.bin".to_string());
    }
    if let Some(block) = &chunk.block_1b {
        std::fs::write(out_dir.join("block_1b.bin"), block)?;
        manifest.block_1b = Some("block_1b.bin".to_string());
    }
    if let Some(block) = &chunk.block_1c {
        std::fs::write(out_dir.join("block_1c.bin"), block)?;
        manifest.block_1e = Some("block_1c.bin".to_string());
    }
    if let Some(block) = &chunk.block_1e {
        std::fs::write(out_dir.join("block_1e.bin"), block)?;
        manifest.block_1e = Some("block_1e.bin".to_string());
    }
    if let Some(block) = &chunk.block_1f {
        std::fs::write(out_dir.join("block_1f.bin"), block)?;
        manifest.block_1f = Some("block_1f.bin".to_string());
    }
    if let Some(block) = &chunk.block_20 {
        std::fs::write(out_dir.join("block_20.bin"), block)?;
        manifest.block_20 = Some("block_20.bin".to_string());
    }
    if let Some(block) = &chunk.block_21 {
        std::fs::write(out_dir.join("block_21.bin"), block)?;
        manifest.block_21 = Some("block_21.bin".to_string());
    }
    std::fs::write(out_dir.join("block_22.bin"), &chunk.block_22)?;
    manifest.block_22 = "block_22.bin".to_string();
    if let Some(block) = &chunk.block_23 {
        std::fs::write(out_dir.join("block_23.bin"), block)?;
        manifest.block_23 = Some("block_23.bin".to_string());
    }
    if let Some(block) = &chunk.block_24 {
        std::fs::write(out_dir.join("block_24.bin"), block)?;
        manifest.block_24 = Some("block_24.bin".to_string());
    }
    std::fs::write(out_dir.join("block_25.bin"), &chunk.block_25)?;
    manifest.block_25 = "block_25.bin".to_string();
    if let Some(block) = &chunk.block_26 {
        std::fs::write(out_dir.join("block_26.bin"), block)?;
        manifest.block_26 = Some("block_26.bin".to_string());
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
    let mut num_blocks = 4;

    let mut header;
    let static_geom;
    let mut lights = None;
    let mut player_starts = None;
    let mut block_04 = None;
    let mckh;
    let mut block_06 = None;
    let mut block_07 = None;
    let mut block_08 = None;
    let mut block_09 = None;
    let mut block_0a = None;
    let mut block_0b = None;
    let mut block_0c = None;
    let mut block_0d = None;
    let mut block_0e = None;
    let mut block_0f = None;
    let mut block_10 = None;
    let mut block_11 = None;
    let mut dtnc = None;
    let mut ltnc = None;
    let mut block_14 = None;
    let mut block_15 = None;
    let mut mopp = None;
    let mut block_17 = None;
    let mut block_18 = None;
    let mut block_1a = None;
    let mut block_1b = None;
    let mut block_1c = None;
    let mut block_1e = None;
    let mut block_1f = None;
    let mut block_20 = None;
    let mut block_21 = None;
    let block_22;
    let mut block_23 = None;
    let mut block_24 = None;
    let block_25;
    let mut block_26 = None;
    {
        let header_path = input_dir.join(&manifest.header);
        if verbose {
            println!("Reading header from {header_path:?}");
        }
        let header_bytes = std::fs::read(&header_path)?;
        header = ChunkHeader::from_le_unsized(&header_bytes)?;
    }
    {
        let static_geom_path = input_dir.join(&manifest.static_geom);
        if verbose {
            println!("Reading static geom from {static_geom_path:?}");
        }
        static_geom = std::fs::read(static_geom_path)?;
    }
    if let Some(filename) = &manifest.lights {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading lights from {path:?}");
        }
        let toml = std::fs::read_to_string(path)?;
        let handeditable = toml::from_str::<LightBlockRearranged>(&toml).unwrap();
        let block: LightBlock = handeditable.into();
        lights = Some(block.to_le_bytes());
    }
    if let Some(filename) = &manifest.player_starts {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading player starts from {path:?}");
        }
        player_starts = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_04 {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 04 from {path:?}");
        }
        block_04 = Some(std::fs::read(path)?)
    }
    {
        let mckh_path = input_dir.join(&manifest.mckh);
        if verbose {
            println!("Reading mckh from {mckh_path:?}");
        }
        mckh = std::fs::read(mckh_path)?;
    }
    if let Some(filename) = &manifest.block_06 {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 06 from {path:?}");
        }
        block_06 = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_07 {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 07 from {path:?}");
        }
        block_07 = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_08 {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 08 from {path:?}");
        }
        block_08 = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_09 {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 09 from {path:?}");
        }
        block_09 = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_0a {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 0a from {path:?}");
        }
        block_0a = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_0b {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 0b from {path:?}");
        }
        block_0b = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_0c {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 0c from {path:?}");
        }
        block_0c = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_0d {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 0d from {path:?}");
        }
        block_0d = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_0e {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 0e from {path:?}");
        }
        block_0e = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_0f {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 0f from {path:?}");
        }
        block_0f = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_10 {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 10 from {path:?}");
        }
        block_10 = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_11 {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 11 from {path:?}");
        }
        block_11 = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.dtnc {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading dtnc from {path:?}");
        }
        dtnc = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.ltnc {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading ltnc from {path:?}");
        }
        ltnc = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_14 {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 14 from {path:?}");
        }
        block_14 = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_15 {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 15 from {path:?}");
        }
        block_15 = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.mopp {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading mopp from {path:?}");
        }
        mopp = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_17 {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 17 from {path:?}");
        }
        block_17 = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_18 {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 18 from {path:?}");
        }
        block_18 = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_1a {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 1a from {path:?}");
        }
        block_1a = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_1b {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 1b from {path:?}");
        }
        block_1b = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_1c {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 1c from {path:?}");
        }
        block_1c = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_1e {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 1e from {path:?}");
        }
        block_1e = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_1f {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 1f from {path:?}");
        }
        block_1f = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_20 {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 20 from {path:?}");
        }
        block_20 = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_21 {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 21 from {path:?}");
        }
        block_21 = Some(std::fs::read(path)?)
    }
    {
        let block_22_path = input_dir.join(&manifest.block_22);
        if verbose {
            println!("Reading block 22 from {block_22_path:?}");
        }
        block_22 = std::fs::read(block_22_path)?;
    }
    if let Some(filename) = &manifest.block_23 {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 23 from {path:?}");
        }
        block_23 = Some(std::fs::read(path)?)
    }
    if let Some(filename) = &manifest.block_24 {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 24 from {path:?}");
        }
        block_24 = Some(std::fs::read(path)?)
    }
    {
        let block_25_path = input_dir.join(&manifest.block_25);
        if verbose {
            println!("Reading block 25 from {block_25_path:?}");
        }
        block_25 = std::fs::read(block_25_path)?;
    }
    if let Some(filename) = &manifest.block_26 {
        num_blocks += 1;
        let path = input_dir.join(filename);
        if verbose {
            println!("Reading block 26 from {path:?}");
        }
        block_26 = Some(std::fs::read(path)?)
    }

    header.num_blocks = num_blocks as u32;

    let chunk = Chunk {
        header,
        static_geom,
        lights,
        player_starts,
        block_04,
        mckh,
        block_06,
        block_07,
        block_08,
        block_09,
        block_0a,
        block_0b,
        block_0c,
        block_0d,
        block_0e,
        block_0f,
        block_10,
        block_11,
        dtnc,
        ltnc,
        block_14,
        block_15,
        mopp,
        block_17,
        block_18,
        block_1a,
        block_1b,
        block_1c,
        block_1e,
        block_1f,
        block_20,
        block_21,
        block_22,
        block_23,
        block_24,
        block_25,
        block_26,
    };

    println!("{manifest:?}");
    println!("{:?}", chunk.header);
    std::fs::write(out_file, chunk.to_le_bytes())?;

    Ok(())
}
