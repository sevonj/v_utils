// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use crate::VolitionError;
use crate::util::*;
use crate::{Light, LightAssembled};
use serde::{Deserialize, Serialize};
use serde_with::serde_as;

#[serde_as]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LightBlock {
    pub lights: Vec<LightAssembled>,
    // Lights with their origin changed are still toggled when looking at the original position, so
    // the unknowns probably contain culling AABBs.
    /// Clearing this crashes the game if other unknowns aren't also cleared.
    #[serde_as(as = "Vec<[_; 48]>")] // lazy ass tempfix for making the array work with serde
    pub unknown2: Vec<[u8; 48]>,
    /// Can be cleared without crashing the game. Makes lights disappear.
    pub unknown3: Vec<u16>,
    /// Can be cleared without crashing the game.
    pub unknowns: Vec<u16>,
}

impl LightBlock {
    pub fn from_data(buf: &[u8], data_offset: &mut usize) -> Result<Self, VolitionError> {
        if buf.len() < 8 {
            return Err(VolitionError::BufferTooSmall {
                for_what: "LightBlock header",
                need: 8,
                avail: buf.len(),
            });
        }

        let num_lights = read_u32_le(buf, 0x0);
        let num_unknown = read_u32_le(buf, 0x4);
        *data_offset += 8;

        let mut lights_raw = Vec::with_capacity(num_lights as usize);
        let mut names = Vec::with_capacity(num_lights as usize);
        for _ in 0..num_lights {
            lights_raw.push(Light::from_le_unsized(&buf[*data_offset..])?);
            *data_offset += size_of::<Light>();
        }

        for _ in 0..num_lights {
            let name = read_cstr(buf, *data_offset)?;
            *data_offset += name.len() + 1;
            names.push(name.to_string());
        }

        align(data_offset, 16);

        let mut lights_unkfloats = Vec::with_capacity(num_lights as usize);
        for light in &lights_raw {
            let mut unkfloats = Vec::new();
            if light.num_anim_frames > 0 {
                for _ in 0..light.num_anim_frames {
                    unkfloats.push(read_f32_le(buf, *data_offset));
                    *data_offset += 4;
                }
            }
            lights_unkfloats.push(unkfloats);
        }

        align(data_offset, 16);

        let mut lights_unkshorts = Vec::with_capacity(num_lights as usize);
        for light in &lights_raw {
            let num_unkshorts = light.num_light_unkshorts.unsigned_abs() as usize;
            let mut unkshorts = Vec::with_capacity(num_unkshorts);
            for _ in 0..num_unkshorts {
                unkshorts.push(read_u16_le(buf, *data_offset));
                *data_offset += 2;
            }
            lights_unkshorts.push(unkshorts);
        }

        align(data_offset, 16);

        let num_unknown2 = read_u32_le(buf, *data_offset);
        *data_offset += 4;
        let ptr_unknown2 = read_i32_le(buf, *data_offset);
        if ![0, -1].contains(&ptr_unknown2) {
            return Err(VolitionError::ExpectedExactValue {
                field: "chunk light block ptr_unknown2",
                expected: -1,
                got: ptr_unknown2,
            });
        }
        *data_offset += 4;
        let num_unknown3 = read_u32_le(buf, *data_offset);
        *data_offset += 4;
        let ptr_unknown3 = read_i32_le(buf, *data_offset);
        if ![0, -1].contains(&ptr_unknown3) {
            return Err(VolitionError::ExpectedExactValue {
                field: "chunk light block ptr_unknown3",
                expected: -1,
                got: ptr_unknown3,
            });
        }
        *data_offset += 4;
        let mut unknown2 = Vec::with_capacity(num_unknown2 as usize);

        for _ in 0..num_unknown2 {
            unknown2.push(try_read_bytes::<48>(buf, *data_offset)?);
            *data_offset += 48;
        }

        let mut unknown3 = Vec::with_capacity(num_unknown3 as usize);
        for _ in 0..num_unknown3 {
            unknown3.push(read_u16_le(buf, *data_offset));
            *data_offset += 2;
        }

        align(data_offset, 16);

        let mut unknowns = Vec::with_capacity(num_unknown as usize);
        for _ in 0..num_unknown {
            unknowns.push(read_u16_le(buf, *data_offset));
            *data_offset += 2;
        }

        align(data_offset, 16);

        let lights = lights_raw
            .iter()
            .zip(names)
            .zip(lights_unkfloats)
            .zip(lights_unkshorts)
            .map(|(((light, name), unkf), unks)| LightAssembled::new(light, name, unkf, unks))
            .collect();

        Ok(Self {
            lights,
            unknown2,
            unknown3,
            unknowns,
        })
    }

    /// Serializes to the on-disk lights block format.
    ///
    /// Mirrors the game's load order (`chunk_block01_lights_load`): per-light
    /// f32 arrays are written only when `num_light_unkfloats` is positive,
    /// per-light u16 arrays carry `num_light_unkshorts.unsigned_abs()`
    /// entries, and every section after the names is padded to 16 bytes.
    /// The two pointer slots of the sub30 header are written as zero; the
    /// game replaces them with in-memory pointers at load time.
    pub fn to_le_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();

        out.extend_from_slice(&(self.lights.len() as u32).to_le_bytes());
        out.extend_from_slice(&(self.unknowns.len() as u32).to_le_bytes());

        for light in &self.lights {
            out.extend_from_slice(&light.to_light().to_le_bytes());
        }

        for light in &self.lights {
            out.extend_from_slice(light.name.as_bytes());
            out.push(0);
        }

        while out.len() % 16 != 0 {
            out.push(0);
        }

        for light in self.lights.iter() {
            for value in &light.anim_frame_values {
                out.extend_from_slice(&value.to_le_bytes());
            }
        }

        while out.len() % 16 != 0 {
            out.push(0);
        }

        for light in &self.lights {
            for value in &light.unkshorts {
                out.extend_from_slice(&value.to_le_bytes());
            }
        }

        while out.len() % 16 != 0 {
            out.push(0);
        }

        out.extend_from_slice(&(self.unknown2.len() as u32).to_le_bytes());
        out.extend_from_slice(&0_u32.to_le_bytes());
        out.extend_from_slice(&(self.unknown3.len() as u32).to_le_bytes());
        out.extend_from_slice(&0_u32.to_le_bytes());

        for record in &self.unknown2 {
            out.extend_from_slice(record);
        }

        for value in &self.unknown3 {
            out.extend_from_slice(&value.to_le_bytes());
        }

        while out.len() % 16 != 0 {
            out.push(0);
        }

        for value in &self.unknowns {
            out.extend_from_slice(&value.to_le_bytes());
        }

        while out.len() % 16 != 0 {
            out.push(0);
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Chunk;
    use std::path::PathBuf;

    #[cfg(not(feature = "no_gamedata"))]
    #[test]
    fn test_cycle_every_light_block() {
        let samples_paths = [
            PathBuf::from("../../samples/chunks1_extracted"),
            PathBuf::from("../../samples/chunks2_extracted"),
            PathBuf::from("../../samples/chunks3_extracted"),
            PathBuf::from("../../samples/city_load_extracted"),
        ];

        let mut num_failed = 0;
        let mut num_tested = 0;
        for samples_path in samples_paths {
            for entry in std::fs::read_dir(samples_path).unwrap() {
                let entry = entry.unwrap();
                let path = entry.path();

                if !entry.metadata().unwrap().is_file() || path.extension().unwrap() != "chunk_pc" {
                    continue;
                }

                let buf = std::fs::read(&path).unwrap();
                let chunk = Chunk::from_data(&buf, &mut 0).unwrap();

                let Some(lights_buf) = &chunk.lights else {
                    continue;
                };
                num_tested += 1;

                let lights = LightBlock::from_data(lights_buf, &mut 0).unwrap();
                let out_buf = lights.to_le_bytes();

                if out_buf != *lights_buf {
                    num_failed += 1;
                    println!("ERR: {path:?}");
                    println!(
                        "exp len: {:X}, got len: {:X}",
                        lights_buf.len(),
                        out_buf.len()
                    );
                }
            }
        }
        println!("num_tested: {num_tested:?}, num_failed: {num_failed:?}");
        assert!(num_tested > 0);
        assert_eq!(num_failed, 0);
    }

    #[cfg(not(feature = "no_gamedata"))]
    #[test]
    fn test_cycle_every_light_block_toml() {
        let samples_paths = [
            PathBuf::from("../../samples/chunks1_extracted"),
            PathBuf::from("../../samples/chunks2_extracted"),
            PathBuf::from("../../samples/chunks3_extracted"),
            PathBuf::from("../../samples/city_load_extracted"),
        ];

        let mut num_failed = 0;
        let mut num_tested = 0;
        for samples_path in samples_paths {
            for entry in std::fs::read_dir(samples_path).unwrap() {
                let entry = entry.unwrap();
                let path = entry.path();

                if !entry.metadata().unwrap().is_file() || path.extension().unwrap() != "chunk_pc" {
                    continue;
                }

                let buf = std::fs::read(&path).unwrap();
                let chunk = Chunk::from_data(&buf, &mut 0).unwrap();

                let Some(lights_buf) = &chunk.lights else {
                    continue;
                };
                num_tested += 1;

                let lights = LightBlock::from_data(lights_buf, &mut 0).unwrap();
                let toml = toml::to_string(&lights).unwrap();
                let lights = toml::from_str::<LightBlock>(&toml).unwrap();
                let out_buf = lights.to_le_bytes();

                if out_buf != *lights_buf {
                    num_failed += 1;
                    println!("ERR: {path:?}");
                    println!(
                        "exp len: {:X}, got len: {:X}",
                        lights_buf.len(),
                        out_buf.len()
                    );
                }
            }
        }
        println!("num_tested: {num_tested:?}, num_failed: {num_failed:?}");
        assert!(num_tested > 0);
        assert_eq!(num_failed, 0);
    }
}
