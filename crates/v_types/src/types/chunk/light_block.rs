// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use crate::Light;
use crate::LightAssembled;
use crate::Vector;
use crate::VolitionError;
use crate::util::*;
use serde::{Deserialize, Serialize};

/// They look like bounding boxes, but the relationship is unclear.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LightCullRegion {
    pub bounds_min: Vector,
    pub unknown_0x0c: u32,
    pub bounds_max: Vector,
    pub unknown_0x1c: u32,
    pub unused_0x20: u32,
    pub unused_0x24: u32,
    pub unknown_0x28: u32,
    pub unknown_0x2c: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LightBlock {
    pub lights: Vec<LightAssembled>,
    pub cull_regions: Vec<LightCullRegion>,
    pub cull_indices_probably: Vec<u16>,
    /// Light indices? for unknown purpose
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
            if light.num_brightness_keyframes > 0 {
                for _ in 0..light.num_brightness_keyframes {
                    unkfloats.push(read_f32_le(buf, *data_offset));
                    *data_offset += 4;
                }
            }
            lights_unkfloats.push(unkfloats);
        }

        align(data_offset, 16);

        let mut lights_unkshorts = Vec::with_capacity(num_lights as usize);
        for light in &lights_raw {
            let num_unkshorts = light.num_unkshorts.unsigned_abs() as usize;
            let mut unkshorts = Vec::with_capacity(num_unkshorts);
            for _ in 0..num_unkshorts {
                unkshorts.push(read_u16_le(buf, *data_offset));
                *data_offset += 2;
            }
            lights_unkshorts.push(unkshorts);
        }

        align(data_offset, 16);

        let num_regions = read_u32_le(buf, *data_offset);
        *data_offset += 4;

        let unused1 = read_i32_le(buf, *data_offset);
        *data_offset += 4;
        if unused1 != 0 {
            return Err(VolitionError::ExpectedExactValue {
                field: "chunk light block unused1",
                expected: 0,
                got: unused1,
            });
        }

        let num_indices = read_u32_le(buf, *data_offset);
        *data_offset += 4;

        let unused2 = read_i32_le(buf, *data_offset);
        *data_offset += 4;
        if unused2 != 0 {
            return Err(VolitionError::ExpectedExactValue {
                field: "chunk light block unused2",
                expected: 0,
                got: unused2,
            });
        }

        let mut cull_regions = Vec::with_capacity(num_regions as usize);
        for _ in 0..num_regions {
            let data = try_read_bytes::<48>(buf, *data_offset)?;
            *data_offset += 48;
            cull_regions.push(LightCullRegion {
                bounds_min: Vector::from_le_unsized(&data)?,
                unknown_0x0c: read_u32_le(&data, 0xc),
                bounds_max: Vector::from_le_unsized(&data[0x10..])?,
                unknown_0x1c: read_u32_le(&data, 0x1c),
                unused_0x20: read_u32_le(&data, 0x20),
                unused_0x24: read_u32_le(&data, 0x24),
                unknown_0x28: read_u32_le(&data, 0x28),
                unknown_0x2c: read_u32_le(&data, 0x2c),
            });
        }

        let mut cull_indices_probably = Vec::with_capacity(num_indices as usize);
        for _ in 0..num_indices {
            cull_indices_probably.push(read_u16_le(buf, *data_offset));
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
            cull_regions,
            cull_indices_probably,
            unknowns,
        })
    }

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
            for value in &light.brightness_keyframes {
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

        out.extend_from_slice(&(self.cull_regions.len() as u32).to_le_bytes());
        out.extend_from_slice(&0_u32.to_le_bytes());
        out.extend_from_slice(&(self.cull_indices_probably.len() as u32).to_le_bytes());
        out.extend_from_slice(&0_u32.to_le_bytes());

        for region in &self.cull_regions {
            out.extend_from_slice(&region.bounds_min.to_le_bytes());
            out.extend_from_slice(&region.unknown_0x0c.to_le_bytes());
            out.extend_from_slice(&region.bounds_max.to_le_bytes());
            out.extend_from_slice(&region.unknown_0x1c.to_le_bytes());
            out.extend_from_slice(&region.unused_0x20.to_le_bytes());
            out.extend_from_slice(&region.unused_0x24.to_le_bytes());
            out.extend_from_slice(&region.unknown_0x28.to_le_bytes());
            out.extend_from_slice(&region.unknown_0x2c.to_le_bytes());
        }

        for value in &self.cull_indices_probably {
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
