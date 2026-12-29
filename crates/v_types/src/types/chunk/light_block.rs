// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use crate::Light;
use crate::LightCullTree;
use crate::LightRearranged;
use crate::VolitionError;
use crate::util::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct LightBlock {
    pub lights: Vec<Light>,
    pub names: Vec<String>,
    pub brightness_keyframes: Vec<f32>,
    pub unkshorts: Vec<u16>,
    pub cull_tree: LightCullTree,
    /// Light indices for unknown purpose.
    /// Deleting them seems to make no difference.
    /// Includes mostly parented, but also a few unparented lights.
    /// Includes most, but not all parented lights.
    pub unknowns: Vec<u16>,
}

impl LightBlock {
    /// Returns (LightBlock, end_offset).
    pub fn from_bytes(buf: &[u8], start_offset: usize) -> Result<(Self, usize), VolitionError> {
        if buf.len() < start_offset + 8 {
            return Err(VolitionError::BufferTooSmall {
                for_what: "LightBlock header",
                need: start_offset + 8,
                avail: buf.len(),
            });
        }

        let mut offset = start_offset;

        let num_lights = read_u32_le(buf, offset);
        let num_unknown = read_u32_le(buf, offset + 4);
        offset += 8;

        let mut lights = Vec::with_capacity(num_lights as usize);
        let mut names = Vec::with_capacity(num_lights as usize);

        for _ in 0..num_lights {
            lights.push(Light::from_bytes(&buf[offset..])?);
            offset += Light::SIZE;
        }

        for _ in 0..num_lights {
            let name = read_cstr(buf, offset)?;
            offset += name.len() + 1;
            names.push(name.to_string());
        }

        offset = aligned(offset, 16);

        let mut brightness_keyframes = Vec::with_capacity(num_lights as usize);
        for light in &lights {
            if light.num_brightness_keyframes > 0 {
                for _ in 0..light.num_brightness_keyframes {
                    brightness_keyframes.push(read_f32_le(buf, offset));
                    offset += 4;
                }
            }
        }

        offset = aligned(offset, 16);

        let mut unkshorts = Vec::with_capacity(num_lights as usize);
        for light in &lights {
            let num_unkshorts = light.num_unkshorts.unsigned_abs() as usize;
            for _ in 0..num_unkshorts {
                unkshorts.push(read_u16_le(buf, offset));
                offset += 2;
            }
        }

        offset = aligned(offset, 16);

        let (cull_tree, cull_end) = LightCullTree::from_bytes(buf, offset)?;
        offset = cull_end;

        offset = aligned(offset, 16);

        let mut unknowns = Vec::with_capacity(num_unknown as usize);
        for _ in 0..num_unknown {
            unknowns.push(read_u16_le(buf, offset));
            offset += 2;
        }

        offset = aligned(offset, 16);

        Ok((
            Self {
                lights,
                names,
                brightness_keyframes,
                unkshorts,
                cull_tree,
                unknowns,
            },
            offset,
        ))
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();

        out.extend_from_slice(&(self.lights.len() as u32).to_le_bytes());
        out.extend_from_slice(&(self.unknowns.len() as u32).to_le_bytes());

        for light in &self.lights {
            out.extend_from_slice(&light.to_bytes());
        }

        for name in &self.names {
            out.extend_from_slice(name.as_bytes());
            out.push(0);
        }

        while out.len() % 16 != 0 {
            out.push(0);
        }

        for value in &self.brightness_keyframes {
            out.extend_from_slice(&value.to_le_bytes());
        }

        while out.len() % 16 != 0 {
            out.push(0);
        }

        for value in &self.unkshorts {
            out.extend_from_slice(&value.to_le_bytes());
        }

        while out.len() % 16 != 0 {
            out.push(0);
        }

        out.extend_from_slice(&self.cull_tree.to_bytes());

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

/// Rearranged for hand editing.
/// Cull tree is discarded and a new one is crunched in its place.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LightBlockRearranged {
    pub lights: Vec<LightRearranged>,
}

impl From<&LightBlock> for LightBlockRearranged {
    fn from(light_block: &LightBlock) -> Self {
        let mut lights = Vec::with_capacity(light_block.lights.len());

        let mut keyframe_start = 0;
        let mut unkshorts_start = 0;
        for i in 0..light_block.lights.len() {
            let light = &light_block.lights[i];
            let name = light_block.names[i].to_string();
            let keyframe_end = keyframe_start + light.num_brightness_keyframes as usize;
            let keyframes = light_block.brightness_keyframes[keyframe_start..keyframe_end].to_vec();
            let unkshorts_end = unkshorts_start + light.num_unkshorts as usize;
            let unkshorts = light_block.unkshorts[unkshorts_start..unkshorts_end].to_vec();
            let included_in_unknown_array = light_block.unknowns.contains(&(i as u16));

            lights.push(LightRearranged::new(
                light,
                name,
                keyframes,
                unkshorts,
                included_in_unknown_array,
            ));

            keyframe_start = keyframe_end;
            unkshorts_start = unkshorts_end;
        }

        Self { lights }
    }
}

#[allow(clippy::from_over_into)]
impl Into<LightBlock> for LightBlockRearranged {
    fn into(self) -> LightBlock {
        let lights: Vec<Light> = self.lights.iter().map(LightRearranged::to_light).collect();

        let (num_keyframes, num_unkshorts) = {
            let mut num_keyframes = 0;
            let mut num_unkshorts = 0;
            for light in &self.lights {
                num_keyframes += light.brightness_keyframes.len();
                num_unkshorts += light.unkshorts.len();
            }
            (num_keyframes, num_unkshorts)
        };

        let mut names = Vec::with_capacity(self.lights.len());
        let mut brightness_keyframes: Vec<f32> = Vec::with_capacity(num_keyframes);
        let mut unkshorts = Vec::with_capacity(num_unkshorts);
        let mut unknowns = Vec::new();
        for (i, light) in self.lights.iter().enumerate() {
            names.push(light.name.clone());
            brightness_keyframes.extend_from_slice(&light.brightness_keyframes);
            unkshorts.extend_from_slice(&light.unkshorts);
            if light.included_in_unknown_array {
                unknowns.push(i as u16);
            }
        }

        let cull_tree = LightCullTree::generate(&lights);

        LightBlock {
            lights,
            names,
            brightness_keyframes,
            unkshorts,
            cull_tree,
            unknowns,
        }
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
            PathBuf::from("../../samples/old/chunks1_extracted"),
            PathBuf::from("../../samples/old/chunks2_extracted"),
            PathBuf::from("../../samples/old/chunks3_extracted"),
            PathBuf::from("../../samples/old/city_load_extracted"),
        ];

        let mut num_failed = 0;
        let mut num_tested = 0;
        for samples_path in samples_paths {
            if !samples_path.exists() {
                continue;
            }
            for entry in std::fs::read_dir(samples_path).unwrap() {
                let entry = entry.unwrap();
                let path = entry.path();

                if !entry.metadata().unwrap().is_file() || path.extension().unwrap() != "chunk_pc" {
                    continue;
                }

                let buf = std::fs::read(&path).unwrap();
                let chunk = Chunk::from_bytes(&buf).unwrap();

                let Some(lights_buf) = &chunk.lights else {
                    continue;
                };
                num_tested += 1;

                let (lights, _) = LightBlock::from_bytes(lights_buf, 0).unwrap();
                let out_buf = lights.to_bytes();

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
        println!("num_tested: {num_tested}, num_failed: {num_failed}");
        assert_eq!(num_failed, 0);
    }
}
