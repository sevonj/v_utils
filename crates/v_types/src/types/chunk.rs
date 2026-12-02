// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

mod light_block;

pub use light_block::*;

use crate::FileType;
use crate::Vector;
use crate::VolitionError;
use crate::util::*;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct Chunk {
    pub header: ChunkHeader,
    pub static_geom: Vec<u8>,
    pub lights: Option<Vec<u8>>,
    pub player_starts: Option<Vec<u8>>,
    pub block_04: Option<Vec<u8>>,
    pub mckh: Vec<u8>,
    pub block_06: Option<Vec<u8>>,
    pub block_07: Option<Vec<u8>>,
    pub block_08: Option<Vec<u8>>,
    pub block_09: Option<Vec<u8>>,
    pub block_0a: Option<Vec<u8>>,
    pub block_0b: Option<Vec<u8>>,
    pub block_0c: Option<Vec<u8>>,
    pub block_0d: Option<Vec<u8>>,
    pub block_0e: Option<Vec<u8>>,
    pub block_0f: Option<Vec<u8>>,
    pub block_10: Option<Vec<u8>>,
    pub block_11: Option<Vec<u8>>,
    pub dtnc: Option<Vec<u8>>,
    pub ltnc: Option<Vec<u8>>,
    pub block_14: Option<Vec<u8>>,
    pub block_15: Option<Vec<u8>>,
    pub mopp: Option<Vec<u8>>,
    pub block_17: Option<Vec<u8>>,
    pub block_18: Option<Vec<u8>>,
    pub block_1a: Option<Vec<u8>>,
    pub block_1b: Option<Vec<u8>>,
    pub block_1e: Option<Vec<u8>>,
    pub block_1f: Option<Vec<u8>>,
    pub block_20: Option<Vec<u8>>,
    pub block_21: Option<Vec<u8>>,
    pub block_22: Vec<u8>,
    pub block_23: Option<Vec<u8>>,
    pub block_24: Option<Vec<u8>>,
    pub block_25: Vec<u8>,
    pub block_26: Option<Vec<u8>>,
}

impl Chunk {
    pub fn from_data(buf: &[u8], data_offset: &mut usize) -> Result<Self, VolitionError> {
        let header = ChunkHeader::from_le_unsized(buf)?;
        *data_offset += size_of::<ChunkHeader>();

        let num_blocks = header.num_blocks as usize;

        let mut block_dir = Vec::with_capacity(num_blocks);
        let dir_offset = buf
            .len()
            .checked_sub(num_blocks * size_of::<ChunkBlockEntry>())
            .ok_or(VolitionError::BufferTooSmall {
                for_what: "Chunk::block_directory",
                need: num_blocks * size_of::<ChunkBlockEntry>(),
                avail: buf.len(),
            })?;

        for i in 0..num_blocks {
            let entry = dir_offset + i * 12;
            block_dir.push(ChunkBlockEntry {
                block_type: read_u32_le(buf, entry),
                len: read_u32_le(buf, entry + 4),
                off: read_u32_le(buf, entry + 8),
            });
        }

        let mut static_geom = Vec::new();
        let mut lights = None;
        let mut player_starts = None;
        let mut block_04 = None;
        let mut mckh = Vec::new();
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
        let mut block_12 = None;
        let mut block_13 = None;
        let mut block_14 = None;
        let mut block_15 = None;
        let mut block_16 = None;
        let mut block_17 = None;
        let mut block_18 = None;
        let mut block_1a = None;
        let mut block_1b = None;
        let mut block_1e = None;
        let mut block_1f = None;
        let mut block_20 = None;
        let mut block_21 = None;
        let mut block_22 = Vec::new();
        let mut block_23 = None;
        let mut block_24 = None;
        let mut block_25 = Vec::new();
        let mut block_26 = None;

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
                0x04 => block_04 = Some(raw.to_vec()),
                0x05 => mckh = raw.to_vec(),
                0x06 => block_06 = Some(raw.to_vec()),
                0x07 => block_07 = Some(raw.to_vec()),
                0x08 => block_08 = Some(raw.to_vec()),
                0x09 => block_09 = Some(raw.to_vec()),
                0x0a => block_0a = Some(raw.to_vec()),
                0x0b => block_0b = Some(raw.to_vec()),
                0x0c => block_0c = Some(raw.to_vec()),
                0x0d => block_0d = Some(raw.to_vec()),
                0x0e => block_0e = Some(raw.to_vec()),
                0x0f => block_0f = Some(raw.to_vec()),
                0x10 => block_10 = Some(raw.to_vec()),
                0x11 => block_11 = Some(raw.to_vec()),
                0x12 => block_12 = Some(raw.to_vec()),
                0x13 => block_13 = Some(raw.to_vec()),
                0x14 => block_14 = Some(raw.to_vec()),
                0x15 => block_15 = Some(raw.to_vec()),
                0x16 => block_16 = Some(raw.to_vec()),
                0x17 => block_17 = Some(raw.to_vec()),
                0x18 => block_18 = Some(raw.to_vec()),
                0x1a => block_1a = Some(raw.to_vec()),
                0x1b => block_1b = Some(raw.to_vec()),
                0x1e => block_1e = Some(raw.to_vec()),
                0x1f => block_1f = Some(raw.to_vec()),
                0x20 => block_20 = Some(raw.to_vec()),
                0x21 => block_21 = Some(raw.to_vec()),
                0x22 => block_22 = raw.to_vec(),
                0x23 => block_23 = Some(raw.to_vec()),
                0x24 => block_24 = Some(raw.to_vec()),
                0x25 => block_25 = raw.to_vec(),
                0x26 => block_26 = Some(raw.to_vec()),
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
            dtnc: block_12,
            ltnc: block_13,
            block_14,
            block_15,
            mopp: block_16,
            block_17,
            block_18,
            block_1a,
            block_1b,
            block_1e,
            block_1f,
            block_20,
            block_21,
            block_22,
            block_23,
            block_24,
            block_25,
            block_26,
        })
    }

    /// Serializes to the on-disk chunk format: header, then the present blocks
    /// in ascending block type order with each block offset aligned to 16
    /// bytes, then the block directory. Directory entries end up sorted by
    /// block type, matching the original files.
    ///
    /// `header.num_blocks` is written as the number of present blocks rather
    /// than the value stored in `self.header`.
    pub fn to_le_bytes(&self) -> Vec<u8> {
        let optional = [
            (0x01, &self.lights),
            (0x03, &self.player_starts),
            (0x04, &self.block_04),
            (0x06, &self.block_06),
            (0x07, &self.block_07),
            (0x08, &self.block_08),
            (0x09, &self.block_09),
            (0x0a, &self.block_0a),
            (0x0b, &self.block_0b),
            (0x0c, &self.block_0c),
            (0x0d, &self.block_0d),
            (0x0e, &self.block_0e),
            (0x0f, &self.block_0f),
            (0x10, &self.block_10),
            (0x11, &self.block_11),
            (0x12, &self.dtnc),
            (0x13, &self.ltnc),
            (0x14, &self.block_14),
            (0x15, &self.block_15),
            (0x16, &self.mopp),
            (0x17, &self.block_17),
            (0x18, &self.block_18),
            (0x1a, &self.block_1a),
            (0x1b, &self.block_1b),
            (0x1e, &self.block_1e),
            (0x1f, &self.block_1f),
            (0x20, &self.block_20),
            (0x21, &self.block_21),
            (0x23, &self.block_23),
            (0x24, &self.block_24),
            (0x26, &self.block_26),
        ];

        let mut blocks: Vec<(u32, &[u8])> = vec![
            (0x00, &self.static_geom),
            (0x05, &self.mckh),
            (0x22, &self.block_22),
            (0x25, &self.block_25),
        ];
        blocks.extend(optional.into_iter().filter_map(|(block_type, data)| {
            data.as_ref().map(|data| (block_type, data.as_slice()))
        }));
        blocks.sort_by_key(|&(block_type, _)| block_type);

        let mut header = self.header.clone();
        header.num_blocks = blocks.len() as u32;

        let mut out = Vec::new();
        out.extend_from_slice(&header.to_le_bytes());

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

    // Very likely checksums
    pub hash_0x14: i32,
    pub hash_0x18: i32,
    pub hash_0x1c: i32,
    pub hash_0x20: i32,
    pub hash_0x24: i32,
    pub hash_0x28: i32,
    pub hash_0x2c: i32,
    pub hash_0x30: i32,
    pub hash_0x34: i32,
    pub hash_0x38: i32,
    pub hash_0x3c: i32,
    pub hash_0x40: i32,
    pub hash_0x44: i32,
    pub hash_0x48: i32,
    pub hash_0x4c: i32,
    pub hash_0x50: i32,
    pub hash_0x54: i32,
    pub hash_0x58: i32,
    pub hash_0x5c: i32,
    pub hash_0x60: i32,
    pub hash_0x64: i32,
    pub hash_0x68: i32,
    pub hash_0x6c: i32,
    pub hash_0x70: i32,
    pub hash_0x74: i32,
    pub hash_0x78: i32,
    pub hash_0x7c: i32,
    pub hash_0x80: i32,
    pub hash_0x84: i32,
    pub hash_0x88: i32,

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

    pub fn from_le_unsized(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<Self>(buf)?;
        Self::from_le_bytes(buf[..size_of::<Self>()].try_into().unwrap())
    }

    pub fn from_le_bytes(buf: &[u8; size_of::<Self>()]) -> Result<Self, VolitionError> {
        let magic = read_i32_le(buf, 0);
        if magic != Self::SIGNATURE {
            return Err(VolitionError::InvalidSignature(FileType::Chunk, magic));
        }

        let version = read_u32_le(buf, 0x4);
        if version != Self::VERSION {
            return Err(VolitionError::UnknownVersion(FileType::Chunk, version));
        }

        Ok(Self {
            magic,
            version,
            header0x08: read_i32_le(buf, 0x8),
            flags: read_i32_le(buf, 0xc),
            num_blocks: read_u32_le(buf, 0x10),
            hash_0x14: read_i32_le(buf, 0x14),
            hash_0x18: read_i32_le(buf, 0x18),
            hash_0x1c: read_i32_le(buf, 0x1c),
            hash_0x20: read_i32_le(buf, 0x20),
            hash_0x24: read_i32_le(buf, 0x24),
            hash_0x28: read_i32_le(buf, 0x28),
            hash_0x2c: read_i32_le(buf, 0x2c),
            hash_0x30: read_i32_le(buf, 0x30),
            hash_0x34: read_i32_le(buf, 0x34),
            hash_0x38: read_i32_le(buf, 0x38),
            hash_0x3c: read_i32_le(buf, 0x3c),
            hash_0x40: read_i32_le(buf, 0x40),
            hash_0x44: read_i32_le(buf, 0x44),
            hash_0x48: read_i32_le(buf, 0x48),
            hash_0x4c: read_i32_le(buf, 0x4c),
            hash_0x50: read_i32_le(buf, 0x50),
            hash_0x54: read_i32_le(buf, 0x54),
            hash_0x58: read_i32_le(buf, 0x58),
            hash_0x5c: read_i32_le(buf, 0x5c),
            hash_0x60: read_i32_le(buf, 0x60),
            hash_0x64: read_i32_le(buf, 0x64),
            hash_0x68: read_i32_le(buf, 0x68),
            hash_0x6c: read_i32_le(buf, 0x6c),
            hash_0x70: read_i32_le(buf, 0x70),
            hash_0x74: read_i32_le(buf, 0x74),
            hash_0x78: read_i32_le(buf, 0x78),
            hash_0x7c: read_i32_le(buf, 0x7c),
            hash_0x80: read_i32_le(buf, 0x80),
            hash_0x84: read_i32_le(buf, 0x84),
            hash_0x88: read_i32_le(buf, 0x88),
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
            bbox_min: Vector::from_le_unsized(&buf[0xd4..])?,
            bbox_max: Vector::from_le_unsized(&buf[0xe0..])?,
            bbox_min_y: read_f32_le(buf, 0xec),
            num_unknown32: read_u32_le(buf, 0xf0),
        })
    }

    pub fn to_le_bytes(&self) -> [u8; size_of::<Self>()] {
        let mut bytes = [0; size_of::<Self>()];

        bytes[0x00..0x04].copy_from_slice(&Self::SIGNATURE.to_le_bytes());
        bytes[0x04..0x08].copy_from_slice(&Self::VERSION.to_le_bytes());
        bytes[0x08..0x0c].copy_from_slice(&self.header0x08.to_le_bytes());
        bytes[0x0c..0x10].copy_from_slice(&self.flags.to_le_bytes());
        bytes[0x10..0x14].copy_from_slice(&self.num_blocks.to_le_bytes());
        bytes[0x14..0x18].copy_from_slice(&self.hash_0x14.to_le_bytes());
        bytes[0x18..0x1c].copy_from_slice(&self.hash_0x18.to_le_bytes());
        bytes[0x1c..0x20].copy_from_slice(&self.hash_0x1c.to_le_bytes());
        bytes[0x20..0x24].copy_from_slice(&self.hash_0x20.to_le_bytes());
        bytes[0x24..0x28].copy_from_slice(&self.hash_0x24.to_le_bytes());
        bytes[0x28..0x2c].copy_from_slice(&self.hash_0x28.to_le_bytes());
        bytes[0x2c..0x30].copy_from_slice(&self.hash_0x2c.to_le_bytes());
        bytes[0x30..0x34].copy_from_slice(&self.hash_0x30.to_le_bytes());
        bytes[0x34..0x38].copy_from_slice(&self.hash_0x34.to_le_bytes());
        bytes[0x38..0x3c].copy_from_slice(&self.hash_0x38.to_le_bytes());
        bytes[0x3c..0x40].copy_from_slice(&self.hash_0x3c.to_le_bytes());
        bytes[0x40..0x44].copy_from_slice(&self.hash_0x40.to_le_bytes());
        bytes[0x44..0x48].copy_from_slice(&self.hash_0x44.to_le_bytes());
        bytes[0x48..0x4c].copy_from_slice(&self.hash_0x48.to_le_bytes());
        bytes[0x4c..0x50].copy_from_slice(&self.hash_0x4c.to_le_bytes());
        bytes[0x50..0x54].copy_from_slice(&self.hash_0x50.to_le_bytes());
        bytes[0x54..0x58].copy_from_slice(&self.hash_0x54.to_le_bytes());
        bytes[0x58..0x5c].copy_from_slice(&self.hash_0x58.to_le_bytes());
        bytes[0x5c..0x60].copy_from_slice(&self.hash_0x5c.to_le_bytes());
        bytes[0x60..0x64].copy_from_slice(&self.hash_0x60.to_le_bytes());
        bytes[0x64..0x68].copy_from_slice(&self.hash_0x64.to_le_bytes());
        bytes[0x68..0x6c].copy_from_slice(&self.hash_0x68.to_le_bytes());
        bytes[0x6c..0x70].copy_from_slice(&self.hash_0x6c.to_le_bytes());
        bytes[0x70..0x74].copy_from_slice(&self.hash_0x70.to_le_bytes());
        bytes[0x74..0x78].copy_from_slice(&self.hash_0x74.to_le_bytes());
        bytes[0x78..0x7c].copy_from_slice(&self.hash_0x78.to_le_bytes());
        bytes[0x7c..0x80].copy_from_slice(&self.hash_0x7c.to_le_bytes());
        bytes[0x80..0x84].copy_from_slice(&self.hash_0x80.to_le_bytes());
        bytes[0x84..0x88].copy_from_slice(&self.hash_0x84.to_le_bytes());
        bytes[0x88..0x8c].copy_from_slice(&self.hash_0x88.to_le_bytes());
        bytes[0x8c..0x90].copy_from_slice(&self.len_gpu_chunk_a.to_le_bytes());
        bytes[0x90..0x94].copy_from_slice(&self.len_gpu_chunk_b.to_le_bytes());
        bytes[0x94..0x98].copy_from_slice(&self.num_objects.to_le_bytes());
        bytes[0x98..0x9c].copy_from_slice(&self.num_unknown23.to_le_bytes());
        bytes[0x9c..0xa0].copy_from_slice(&self.header0x9c.to_le_bytes());
        bytes[0xa0..0xa4].copy_from_slice(&self.header0xa0.to_le_bytes());
        bytes[0xa4..0xa8].copy_from_slice(&self.header0xa4.to_le_bytes());
        bytes[0xa8..0xac].copy_from_slice(&self.header0xa8.to_le_bytes());
        bytes[0xac..0xb0].copy_from_slice(&self.header0xac.to_le_bytes());
        bytes[0xb0..0xb4].copy_from_slice(&self.header0xb0.to_le_bytes());
        bytes[0xb4..0xb8].copy_from_slice(&self.num_mesh_movers.to_le_bytes());
        bytes[0xb8..0xbc].copy_from_slice(&self.num_unknown27.to_le_bytes());
        bytes[0xbc..0xc0].copy_from_slice(&self.num_unknown28.to_le_bytes());
        bytes[0xc0..0xc4].copy_from_slice(&self.num_unknown29.to_le_bytes());
        bytes[0xc4..0xc8].copy_from_slice(&self.num_unknown30.to_le_bytes());
        bytes[0xc8..0xcc].copy_from_slice(&self.num_unknown31.to_le_bytes());
        bytes[0xcc..0xd0].copy_from_slice(&self.header0xcc.to_le_bytes());
        bytes[0xd0..0xd4].copy_from_slice(&self.num_cutscn_skybox_thing.to_le_bytes());
        bytes[0xd4..0xe0].copy_from_slice(&self.bbox_min.to_le_bytes());
        bytes[0xe0..0xec].copy_from_slice(&self.bbox_max.to_le_bytes());
        bytes[0xec..0xf0].copy_from_slice(&self.bbox_min_y.to_le_bytes());
        bytes[0xf0..0xf4].copy_from_slice(&self.num_unknown32.to_le_bytes());

        bytes
    }
}

/// 1:1 from disk
#[derive(Debug, Clone, PartialEq)]
pub struct ChunkBlockEntry {
    pub block_type: u32,
    pub len: u32,
    pub off: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chunk_to_le_bytes_cycle() {
        let mut header_buf = [0u8; size_of::<ChunkHeader>()];
        header_buf[0x00..0x04].copy_from_slice(&ChunkHeader::SIGNATURE.to_le_bytes());
        header_buf[0x04..0x08].copy_from_slice(&ChunkHeader::VERSION.to_le_bytes());
        let header = ChunkHeader::from_le_bytes(&header_buf).unwrap();

        let chunk = Chunk {
            header,
            static_geom: vec![0xAA; 20],
            lights: Some(vec![0xBB; 3]),
            player_starts: None,
            block_04: None,
            mckh: vec![0xCC; 31],
            block_06: None,
            block_07: None,
            block_08: None,
            block_09: None,
            block_0a: None,
            block_0b: None,
            block_0c: None,
            block_0d: None,
            block_0e: None,
            block_0f: None,
            block_10: None,
            block_11: None,
            dtnc: None,
            ltnc: None,
            block_14: None,
            block_15: None,
            mopp: None,
            block_17: None,
            block_18: None,
            block_1a: None,
            block_1b: None,
            block_1e: None,
            block_1f: None,
            block_20: None,
            block_21: None,
            block_22: vec![0xDD; 64],
            block_23: None,
            block_24: None,
            block_25: vec![0xEE; 16],
            block_26: Some(vec![0xFF; 5]),
        };

        let bytes = chunk.to_le_bytes();
        let parsed = Chunk::from_data(&bytes, &mut 0).unwrap();

        assert_eq!(parsed.header.num_blocks, 6);
        assert_eq!(parsed.static_geom, chunk.static_geom);
        assert_eq!(parsed.lights, chunk.lights);
        assert_eq!(parsed.mckh, chunk.mckh);
        assert_eq!(parsed.block_22, chunk.block_22);
        assert_eq!(parsed.block_25, chunk.block_25);
        assert_eq!(parsed.block_26, chunk.block_26);
        assert_eq!(parsed.block_04, None);

        // 16-byte alignment: every block offset is a multiple of 16, and the
        // first block starts right after the padded header
        let dir_offset = bytes.len() - 6 * 12;
        for i in 0..6 {
            let offset = u32::from_le_bytes(
                bytes[dir_offset + i * 12 + 8..dir_offset + i * 12 + 12]
                    .try_into()
                    .unwrap(),
            );
            assert_eq!(offset % 16, 0);
        }
        let first_offset =
            u32::from_le_bytes(bytes[dir_offset + 8..dir_offset + 12].try_into().unwrap());
        assert_eq!(first_offset, 256);

        // Re-serialization is stable
        assert_eq!(parsed.to_le_bytes(), bytes);
    }

    #[test]
    fn test_header_cycle_bytes() {
        let mut buf = vec![];

        buf.extend_from_slice(&ChunkHeader::SIGNATURE.to_le_bytes());
        buf.extend_from_slice(&ChunkHeader::VERSION.to_le_bytes());
        buf.extend_from_slice(&0x11111211_i32.to_le_bytes()); // header0x08: i32,
        buf.extend_from_slice(&0x22222322_i32.to_le_bytes()); // flags: i32,
        buf.extend_from_slice(&0x33333433_i32.to_le_bytes()); // num_blocks: u32,
        buf.extend_from_slice(&0x14141414_i32.to_le_bytes()); // hash_0x14: i32,
        buf.extend_from_slice(&0x18181818_i32.to_le_bytes()); // hash_0x18: i32,
        buf.extend_from_slice(&0x1c1c1c1c_i32.to_le_bytes()); // hash_0x1c: i32,
        buf.extend_from_slice(&0x20202020_i32.to_le_bytes()); // hash_0x20: i32,
        buf.extend_from_slice(&0x24242424_i32.to_le_bytes()); // hash_0x24: i32,
        buf.extend_from_slice(&0x28282828_i32.to_le_bytes()); // hash_0x28: i32,
        buf.extend_from_slice(&0x2c2c2c2c_i32.to_le_bytes()); // hash_0x2c: i32,
        buf.extend_from_slice(&0x30303030_i32.to_le_bytes()); // hash_0x30: i32,
        buf.extend_from_slice(&0x34343434_i32.to_le_bytes()); // hash_0x34: i32,
        buf.extend_from_slice(&0x38383838_i32.to_le_bytes()); // hash_0x38: i32,
        buf.extend_from_slice(&0x3c3c3c3c_i32.to_le_bytes()); // hash_0x3c: i32,
        buf.extend_from_slice(&0x40404040_i32.to_le_bytes()); // hash_0x40: i32,
        buf.extend_from_slice(&0x44444444_i32.to_le_bytes()); // hash_0x44: i32,
        buf.extend_from_slice(&0x48484848_i32.to_le_bytes()); // hash_0x48: i32,
        buf.extend_from_slice(&0x4c4c4c4c_i32.to_le_bytes()); // hash_0x4c: i32,
        buf.extend_from_slice(&0x50505050_i32.to_le_bytes()); // hash_0x50: i32,
        buf.extend_from_slice(&0x54545454_i32.to_le_bytes()); // hash_0x54: i32,
        buf.extend_from_slice(&0x58585858_i32.to_le_bytes()); // hash_0x58: i32,
        buf.extend_from_slice(&0x5c5c5c5c_i32.to_le_bytes()); // hash_0x5c: i32,
        buf.extend_from_slice(&0x60606060_i32.to_le_bytes()); // hash_0x60: i32,
        buf.extend_from_slice(&0x64646464_i32.to_le_bytes()); // hash_0x64: i32,
        buf.extend_from_slice(&0x68686868_i32.to_le_bytes()); // hash_0x68: i32,
        buf.extend_from_slice(&0x6c6c6c6c_i32.to_le_bytes()); // hash_0x6c: i32,
        buf.extend_from_slice(&0x70707070_i32.to_le_bytes()); // hash_0x70: i32,
        buf.extend_from_slice(&0x74747474_i32.to_le_bytes()); // hash_0x74: i32,
        buf.extend_from_slice(&0x78787878_i32.to_le_bytes()); // hash_0x78: i32,
        buf.extend_from_slice(&0x7c7c7c7c_i32.to_le_bytes()); // hash_0x7c: i32,
        buf.extend_from_slice(&0x80808080_u32.to_le_bytes()); // hash_0x80: i32,
        buf.extend_from_slice(&0x84848484_u32.to_le_bytes()); // hash_0x84: i32,
        buf.extend_from_slice(&0x88888888_u32.to_le_bytes()); // hash_0x88: i32,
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
            .to_le_bytes(),
        ); // bbox_min: Vector,
        buf.extend_from_slice(
            &Vector {
                x: -104.0,
                y: -105.,
                z: 60.43,
            }
            .to_le_bytes(),
        ); // bbox_max: Vector,
        buf.extend_from_slice(&1234.43_f32.to_le_bytes()); // bbox_min_y: f32,
        buf.extend_from_slice(&800_i32.to_le_bytes()); // num_unknown32: u32,
        let hed = ChunkHeader::from_le_unsized(&buf).unwrap();
        assert_eq!(buf, hed.to_le_bytes());
    }
}
