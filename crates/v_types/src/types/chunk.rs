// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

mod geometry;
mod light_block;

pub use geometry::*;
pub use light_block::*;

use crate::Vector;
use crate::VolitionError;
use crate::util::*;
use std::collections::HashMap;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct Chunk {
    pub header: ChunkHeader,
    /// Block 0x00. World geometry.
    pub static_geom: Vec<u8>,
    /// Block 0x01. World lights.
    pub lights: Option<Vec<u8>>,
    /// Block 0x03. Player start positions for unknown use.
    pub player_starts: Option<Vec<u8>>,
    /// Block 0x05.
    pub mckh: Vec<u8>,
    /// Block 0x12.
    pub dtnc: Option<Vec<u8>>,
    /// Block 0x13.
    pub ltnc: Option<Vec<u8>>,
    /// Block 0x16. Havok MOPP
    pub mopp: Option<Vec<u8>>,
    /// Block 0x22. Required.
    pub block_22: Vec<u8>,
    /// Block 0x25. Required.
    pub block_25: Vec<u8>,
    /// Other blocks keyed by block type.
    pub extra_blocks: HashMap<u32, Vec<u8>>,
}

impl Chunk {
    pub fn static_geometry(&self) -> Result<ChunkGeometry, VolitionError> {
        let (geometry, _) = ChunkGeometry::from_bytes(&self.static_geom, 0)?;
        Ok(geometry)
    }

    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        let header = ChunkHeader::from_bytes(buf)?;

        let num_blocks = header.num_blocks as usize;

        let mut block_dir = Vec::with_capacity(num_blocks);
        let dir_offset = buf
            .len()
            .checked_sub(num_blocks * ChunkBlockEntry::SIZE)
            .ok_or(VolitionError::BufferTooSmall {
                for_what: "Chunk::block_directory",
                need: num_blocks * ChunkBlockEntry::SIZE,
                avail: buf.len(),
            })?;

        for i in 0..num_blocks {
            let entry = dir_offset + i * ChunkBlockEntry::SIZE;
            block_dir.push(ChunkBlockEntry {
                block_type: read_u32_le(buf, entry),
                len: read_u32_le(buf, entry + 4),
                off: read_u32_le(buf, entry + 8),
            });
        }

        let mut static_geom = Vec::new();
        let mut lights = None;
        let mut player_starts = None;
        let mut mckh = Vec::new();
        let mut dtnc = None;
        let mut ltnc = None;
        let mut mopp = None;
        let mut block_22 = Vec::new();
        let mut block_25 = Vec::new();
        let mut extra_blocks = HashMap::new();

        let mut visited_blocks = HashSet::new();

        for entry in block_dir {
            if visited_blocks.contains(&entry.off) {
                return Err(VolitionError::UnexpectedValue {
                    desc: "Chunk: duplicate block",
                    got: entry.block_type as i32,
                });
            }
            visited_blocks.insert(entry.off);

            let block_offset = entry.off as usize;

            let raw = buf
                .get(block_offset..block_offset + entry.len as usize)
                .ok_or(VolitionError::BufferTooSmall {
                    for_what: "Chunk block",
                    need: block_offset + entry.len as usize,
                    avail: buf.len(),
                })?;

            match entry.block_type {
                0x00 => static_geom = raw.to_vec(),
                0x01 => lights = Some(raw.to_vec()),
                0x03 => player_starts = Some(raw.to_vec()),
                0x05 => mckh = raw.to_vec(),
                0x12 => dtnc = Some(raw.to_vec()),
                0x13 => ltnc = Some(raw.to_vec()),
                0x16 => mopp = Some(raw.to_vec()),
                0x22 => block_22 = raw.to_vec(),
                0x25 => block_25 = raw.to_vec(),
                0x04
                | 0x06..=0x11
                | 0x14..=0x15
                | 0x17..=0x18
                | 0x1a..=0x1c
                | 0x1e..=0x21
                | 0x23..=0x24
                | 0x26 => {
                    extra_blocks.insert(entry.block_type, raw.to_vec());
                }
                _ => {
                    return Err(VolitionError::UnexpectedValue {
                        desc: "Chunk: unknown block type",
                        got: entry.block_type as i32,
                    });
                }
            }
        }

        Ok(Self {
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
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut blocks: Vec<(u32, &[u8])> = vec![
            (0x00, &self.static_geom),
            (0x05, &self.mckh),
            (0x22, &self.block_22),
            (0x25, &self.block_25),
        ];

        let optional = [
            (0x01, &self.lights),
            (0x03, &self.player_starts),
            (0x12, &self.dtnc),
            (0x13, &self.ltnc),
            (0x16, &self.mopp),
        ];
        blocks.extend(optional.into_iter().filter_map(|(block_type, data)| {
            data.as_ref().map(|data| (block_type, data.as_slice()))
        }));

        blocks.extend(
            self.extra_blocks
                .iter()
                .map(|(&block_type, data)| (block_type, data.as_slice())),
        );

        blocks.sort_by_key(|&(block_type, _)| block_type);

        let mut header = self.header.clone();
        header.num_blocks = blocks.len() as u32;

        let mut out = Vec::new();
        out.extend_from_slice(&header.to_bytes());

        let mut directory = Vec::with_capacity(blocks.len());
        for (block_type, data) in &blocks {
            while out.len() % 16 != 0 {
                out.push(0);
            }
            directory.push((*block_type, data.len() as u32, out.len() as u32));
            out.extend_from_slice(data);
        }

        for (block_type, size, offset) in directory {
            out.extend_from_slice(&block_type.to_le_bytes());
            out.extend_from_slice(&size.to_le_bytes());
            out.extend_from_slice(&offset.to_le_bytes());
        }

        out
    }
}

/// 1:1 from disk
#[derive(Debug, Clone)]
#[repr(C)]
pub struct ChunkHeader {
    pub magic: i32,
    pub version: u32,

    pub header0x08: i32,
    pub flags: i32,
    pub num_blocks: u32,

    // Very likely checksums (i32s starting at 0x14..=0x88)
    pub hashes: [i32; 30],

    /// First half of GPU chunk. Contains models.
    pub len_gpu_chunk_a: u32,
    /// Second half of GPU chunk.
    /// Probably contains destroyable objects or something weird.
    pub len_gpu_chunk_b: u32,

    pub num_objects: u32,
    pub num_unknown23: u32,
    /// num_something?
    pub header0x9c: i32,
    /// num_something?
    pub header0xa0: u32,
    /// num_something?
    pub header0xa4: u32,
    /// num_something?
    pub header0xa8: u32,
    /// num_something?
    pub header0xac: u32,
    /// num_something?
    pub header0xb0: u32,

    pub num_mesh_movers: u32,
    pub num_unknown27: u32,
    pub num_unknown28: u32,
    pub num_unknown29: u32,
    pub num_unknown30: u32,
    pub num_unknown31: u32,

    /// num_something?
    pub header0xcc: u32,

    /// Always zero, except in these 4 chunks:
    /// sr2_intaicutjyucar, sr2_intarcutlimo, sr2_intdkmissunkdk, sr2_skybox
    pub num_cutscn_skybox_thing: u32,

    /// Load bounds???
    pub bbox_min: Vector,
    /// Load bounds???
    pub bbox_max: Vector,
    /// Repeat of bbox_min.y?
    pub bbox_min_y: f32,

    /// Located between mesh mover stuff
    pub num_unknown32: u32,
}

impl ChunkHeader {
    pub const SIGNATURE: i32 = 0xBBCACA12_u32 as i32;
    pub const VERSION: u32 = 121;
    pub const SIZE: usize = 0xf4;

    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<Self>(buf)?;

        let magic = read_i32_le(buf, 0);
        let version = read_u32_le(buf, 0x4);

        Ok(Self {
            magic,
            version,
            header0x08: read_i32_le(buf, 0x8),
            flags: read_i32_le(buf, 0xc),
            num_blocks: read_u32_le(buf, 0x10),
            hashes: {
                let mut arr = [0i32; 30];
                for (i, item) in arr.iter_mut().enumerate() {
                    *item = read_i32_le(buf, 0x14 + i * 4);
                }
                arr
            },
            len_gpu_chunk_a: read_u32_le(buf, 0x8c),
            len_gpu_chunk_b: read_u32_le(buf, 0x90),
            num_objects: read_u32_le(buf, 0x94),
            num_unknown23: read_u32_le(buf, 0x98),
            header0x9c: read_i32_le(buf, 0x9c),
            header0xa0: read_u32_le(buf, 0xa0),
            header0xa4: read_u32_le(buf, 0xa4),
            header0xa8: read_u32_le(buf, 0xa8),
            header0xac: read_u32_le(buf, 0xac),
            header0xb0: read_u32_le(buf, 0xb0),
            num_mesh_movers: read_u32_le(buf, 0xb4),
            num_unknown27: read_u32_le(buf, 0xb8),
            num_unknown28: read_u32_le(buf, 0xbc),
            num_unknown29: read_u32_le(buf, 0xc0),
            num_unknown30: read_u32_le(buf, 0xc4),
            num_unknown31: read_u32_le(buf, 0xc8),
            header0xcc: read_u32_le(buf, 0xcc),
            num_cutscn_skybox_thing: read_u32_le(buf, 0xd0),
            bbox_min: Vector::from_bytes(&buf[0xd4..])?,
            bbox_max: Vector::from_bytes(&buf[0xe0..])?,
            bbox_min_y: read_f32_le(buf, 0xec),
            num_unknown32: read_u32_le(buf, 0xf0),
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);

        bytes.extend_from_slice(&Self::SIGNATURE.to_le_bytes());
        bytes.extend_from_slice(&Self::VERSION.to_le_bytes());
        bytes.extend_from_slice(&self.header0x08.to_le_bytes());
        bytes.extend_from_slice(&self.flags.to_le_bytes());
        bytes.extend_from_slice(&self.num_blocks.to_le_bytes());
        for hash in &self.hashes {
            bytes.extend_from_slice(&hash.to_le_bytes());
        }
        bytes.extend_from_slice(&self.len_gpu_chunk_a.to_le_bytes());
        bytes.extend_from_slice(&self.len_gpu_chunk_b.to_le_bytes());
        bytes.extend_from_slice(&self.num_objects.to_le_bytes());
        bytes.extend_from_slice(&self.num_unknown23.to_le_bytes());
        bytes.extend_from_slice(&self.header0x9c.to_le_bytes());
        bytes.extend_from_slice(&self.header0xa0.to_le_bytes());
        bytes.extend_from_slice(&self.header0xa4.to_le_bytes());
        bytes.extend_from_slice(&self.header0xa8.to_le_bytes());
        bytes.extend_from_slice(&self.header0xac.to_le_bytes());
        bytes.extend_from_slice(&self.header0xb0.to_le_bytes());
        bytes.extend_from_slice(&self.num_mesh_movers.to_le_bytes());
        bytes.extend_from_slice(&self.num_unknown27.to_le_bytes());
        bytes.extend_from_slice(&self.num_unknown28.to_le_bytes());
        bytes.extend_from_slice(&self.num_unknown29.to_le_bytes());
        bytes.extend_from_slice(&self.num_unknown30.to_le_bytes());
        bytes.extend_from_slice(&self.num_unknown31.to_le_bytes());
        bytes.extend_from_slice(&self.header0xcc.to_le_bytes());
        bytes.extend_from_slice(&self.num_cutscn_skybox_thing.to_le_bytes());
        bytes.extend_from_slice(&self.bbox_min.to_bytes());
        bytes.extend_from_slice(&self.bbox_max.to_bytes());
        bytes.extend_from_slice(&self.bbox_min_y.to_le_bytes());
        bytes.extend_from_slice(&self.num_unknown32.to_le_bytes());

        bytes
    }
}

/// 1:1 from disk
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ChunkBlockEntry {
    pub block_type: u32,
    pub len: u32,
    pub off: u32,
}

impl ChunkBlockEntry {
    pub const SIZE: usize = 12;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chunk_to_bytes_cycle() {
        let mut header_buf = vec![0u8; ChunkHeader::SIZE];
        header_buf[0x00..0x04].copy_from_slice(&ChunkHeader::SIGNATURE.to_le_bytes());
        header_buf[0x04..0x08].copy_from_slice(&ChunkHeader::VERSION.to_le_bytes());
        let header = ChunkHeader::from_bytes(&header_buf).unwrap();

        let mut extra_blocks = std::collections::HashMap::new();
        extra_blocks.insert(0x26, vec![0xFF; 5]);

        let chunk = Chunk {
            header,
            static_geom: vec![0xAA; 20],
            lights: Some(vec![0xBB; 3]),
            player_starts: None,
            mckh: vec![0xCC; 31],
            dtnc: None,
            ltnc: None,
            mopp: None,
            block_22: vec![0xDD; 64],
            block_25: vec![0xEE; 16],
            extra_blocks,
        };

        let bytes = chunk.to_bytes();
        let parsed = Chunk::from_bytes(&bytes).unwrap();

        assert_eq!(parsed.header.num_blocks, 6);
        assert_eq!(parsed.static_geom, chunk.static_geom);
        assert_eq!(parsed.lights, chunk.lights);
        assert_eq!(parsed.mckh, chunk.mckh);
        assert_eq!(parsed.block_22, chunk.block_22);
        assert_eq!(parsed.block_25, chunk.block_25);
        assert_eq!(
            parsed.extra_blocks.get(&0x26),
            chunk.extra_blocks.get(&0x26)
        );
        assert_eq!(parsed.extra_blocks.get(&0x04), None);

        let dir_offset = bytes.len() - 6 * ChunkBlockEntry::SIZE;
        for i in 0..6 {
            let offset = u32::from_le_bytes(
                bytes[dir_offset + i * ChunkBlockEntry::SIZE + 8
                    ..dir_offset + i * ChunkBlockEntry::SIZE + 12]
                    .try_into()
                    .unwrap(),
            );
            assert_eq!(offset % 16, 0);
        }
        let first_offset =
            u32::from_le_bytes(bytes[dir_offset + 8..dir_offset + 12].try_into().unwrap());
        assert_eq!(first_offset, 256);
        assert_eq!(parsed.to_bytes(), bytes);
    }

    #[test]
    fn test_header_cycle_bytes() {
        let mut buf = vec![];

        buf.extend_from_slice(&ChunkHeader::SIGNATURE.to_le_bytes());
        buf.extend_from_slice(&ChunkHeader::VERSION.to_le_bytes());
        buf.extend_from_slice(&0x11111211_i32.to_le_bytes()); // header0x08: i32,
        buf.extend_from_slice(&0x22222322_i32.to_le_bytes()); // flags: i32,
        buf.extend_from_slice(&0x33333433_i32.to_le_bytes()); // num_blocks: u32,
        for i in 0..30 {
            buf.extend_from_slice(&(0x1000 + i as i32).to_le_bytes()); // hashes[i]
        }
        buf.extend_from_slice(&0x12526942_i32.to_le_bytes()); // len_gpu_chunk_a: u32,
        buf.extend_from_slice(&0x12526943_i32.to_le_bytes()); // len_gpu_chunk_b: u32,
        buf.extend_from_slice(&37_i32.to_le_bytes()); // num_objects: u32,
        buf.extend_from_slice(&32_i32.to_le_bytes()); // num_unknown23: u32,
        buf.extend_from_slice(&47_i32.to_le_bytes()); // header0x9c: i32,
        buf.extend_from_slice(&57_i32.to_le_bytes()); // header0xa0: u32,
        buf.extend_from_slice(&67_i32.to_le_bytes()); // header0xa4: u32,
        buf.extend_from_slice(&69_i32.to_le_bytes()); // header0xa8: u32,
        buf.extend_from_slice(&96_i32.to_le_bytes()); // header0xac: u32,
        buf.extend_from_slice(&9000_i32.to_le_bytes()); // header0xb0: u32,
        buf.extend_from_slice(&32_i32.to_le_bytes()); // num_mesh_movers: u32,
        buf.extend_from_slice(&31_i32.to_le_bytes()); // num_unknown27: u32,
        buf.extend_from_slice(&30_i32.to_le_bytes()); // num_unknown28: u32,
        buf.extend_from_slice(&22_i32.to_le_bytes()); // num_unknown29: u32,
        buf.extend_from_slice(&21_i32.to_le_bytes()); // num_unknown30: u32,
        buf.extend_from_slice(&20_i32.to_le_bytes()); // num_unknown31: u32,
        buf.extend_from_slice(&2002002_i32.to_le_bytes()); // header0xcc: u32,
        buf.extend_from_slice(&202_i32.to_le_bytes()); // num_cutscn_skybox_thing: u32,
        buf.extend_from_slice(
            &Vector {
                x: 104.0,
                y: 105.,
                z: -60.43,
            }
            .to_bytes(),
        ); // bbox_min: Vector,
        buf.extend_from_slice(
            &Vector {
                x: -104.0,
                y: -105.,
                z: 60.43,
            }
            .to_bytes(),
        ); // bbox_max: Vector,
        buf.extend_from_slice(&1234.43_f32.to_le_bytes()); // bbox_min_y: f32,
        buf.extend_from_slice(&800_i32.to_le_bytes()); // num_unknown32: u32,
        let hed = ChunkHeader::from_bytes(&buf).unwrap();
        assert_eq!(buf, hed.to_bytes());
    }
}
