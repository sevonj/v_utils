// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use crate::IndexBuffer;
use crate::LodMeshHeader;
use crate::MaterialsRearranged;
use crate::MeshBufferType;
use crate::MeshHeader;
use crate::Surface;
use crate::Vector;
use crate::VertexBuffer;
use crate::VolitionError;
use crate::util::*;

#[derive(Debug, Clone)]
pub struct ChunkGeometry {
    pub texture_names: Vec<String>,
    pub model_header: ChunkModelHeader,
    pub model_stubs: Vec<ChunkModelStub>,
    pub placements: Vec<ChunkPlacement>,
    pub unknown_records: Vec<[u8; 0x64]>,
    pub model_pivots: Vec<ChunkModelPivot>,
    /// World collision, its MOPP blob, and unknown 24 bytes.
    pub collision_data: Vec<u8>,
    pub mesh_buffers: Vec<ChunkMeshBuffer>,
    pub matlib: MaterialsRearranged,
    pub meshes: Vec<ChunkMesh>,
    /// Object records and the rest of section 0, unhandled.
    pub remaining_data: Vec<u8>,
}

impl ChunkGeometry {
    /// Returned offset is the end of the mesh data.
    pub fn from_bytes(buf: &[u8], start_offset: usize) -> Result<(Self, usize), VolitionError> {
        let mut offset = start_offset;

        let num_textures = read_u32(buf, &mut offset, "GeometryBlock::num_textures")? as usize;
        let mut texture_addresses = Vec::new();
        for _ in 0..num_textures {
            texture_addresses.push(read_i32(
                buf,
                &mut offset,
                "GeometryBlock::texture_addresses",
            )?);
        }

        let mut texture_names = Vec::new();
        for _ in 0..num_textures {
            let name = read_cstr(buf, offset)?;
            offset = offset
                .checked_add(name.len() + 1)
                .ok_or(VolitionError::BufferTooSmall {
                    for_what: "GeometryBlock::texture_names",
                    need: usize::MAX,
                    avail: buf.len(),
                })?;
            texture_names.push(name.to_string());
        }

        offset = aligned(offset, 16);
        let model_header = ChunkModelHeader::from_bytes(take(
            buf,
            &mut offset,
            ChunkModelHeader::SIZE,
            "GeometryBlock::model_header",
        )?)?;

        let mut model_stubs = Vec::new();
        offset = aligned(offset, 16);
        for _ in 0..model_header.num_meshes {
            model_stubs.push(ChunkModelStub::from_bytes(take(
                buf,
                &mut offset,
                ChunkModelStub::SIZE,
                "GeometryBlock::model_stubs",
            )?)?);
        }

        let mut placements = Vec::new();
        offset = aligned(offset, 16);
        for _ in 0..model_header.num_placements {
            placements.push(ChunkPlacement::from_bytes(take(
                buf,
                &mut offset,
                ChunkPlacement::SIZE,
                "GeometryBlock::placements",
            )?)?);
        }

        let mut unknown_records = Vec::new();
        offset = aligned(offset, 16);
        for _ in 0..model_header.num_unknown_records {
            let data = take(buf, &mut offset, 0x64, "GeometryBlock::unknown_records")?;
            unknown_records.push(read_bytes::<0x64>(data, 0));
        }

        let mut model_pivots = Vec::new();
        offset = aligned(offset, 16);
        for _ in 0..model_header.num_pivots {
            model_pivots.push(ChunkModelPivot::from_bytes(take(
                buf,
                &mut offset,
                ChunkModelPivot::SIZE,
                "GeometryBlock::model_pivots",
            )?)?);
        }

        offset = aligned(offset, 16);
        let collision_start = offset;
        skip_collision(buf, &mut offset)?;
        if offset > buf.len() {
            return Err(VolitionError::BufferTooSmall {
                for_what: "GeometryBlock::collision_data",
                need: offset,
                avail: buf.len(),
            });
        }
        let collision_data = buf[collision_start..offset].to_vec();

        let mut mesh_buffer_headers = Vec::new();
        for _ in 0..model_header.num_mesh_buffers {
            mesh_buffer_headers.push(IndexBuffer::from_bytes(take(
                buf,
                &mut offset,
                IndexBuffer::SIZE,
                "GeometryBlock::mesh_buffer_headers",
            )?)?);
        }

        let mut vertex_headers = Vec::new();
        for header in &mesh_buffer_headers {
            let mut headers = Vec::new();
            for _ in 0..header.num_vertex_buffers {
                headers.push(VertexBuffer::from_bytes(take(
                    buf,
                    &mut offset,
                    VertexBuffer::SIZE,
                    "GeometryBlock::vertex_headers",
                )?)?);
            }
            vertex_headers.push(headers);
        }

        offset = aligned(offset, 16);
        let mut mesh_buffers = Vec::new();
        for (header, vertex_headers) in mesh_buffer_headers.into_iter().zip(vertex_headers) {
            let buffer_type = header.buffer_type()?;
            let num_indices = header.num_indices as usize;
            let mut vertex_data = Vec::new();
            let mut indices = Vec::new();

            if buffer_type == MeshBufferType::Cpu {
                offset = aligned(offset, 16);
                for vertex_header in &vertex_headers {
                    let len = (vertex_header.num_vertices as usize)
                        .checked_mul(vertex_header.stride as usize)
                        .ok_or(VolitionError::BufferTooSmall {
                            for_what: "GeometryBlock::vertex_data",
                            need: usize::MAX,
                            avail: buf.len(),
                        })?;
                    let data = take(buf, &mut offset, len, "GeometryBlock::vertex_data")?;
                    vertex_data.extend_from_slice(data);
                }

                offset = aligned(offset, 16);
                let len = num_indices
                    .checked_mul(2)
                    .ok_or(VolitionError::BufferTooSmall {
                        for_what: "GeometryBlock::indices",
                        need: usize::MAX,
                        avail: buf.len(),
                    })?;
                let data = take(buf, &mut offset, len, "GeometryBlock::indices")?;
                indices.reserve(num_indices);
                for i in 0..num_indices {
                    indices.push(read_u16_le(data, i * 2));
                }
            }

            mesh_buffers.push(ChunkMeshBuffer {
                header,
                vertex_headers,
                vertex_data,
                indices,
            });
        }

        offset = aligned(offset, 16);
        if offset > buf.len() {
            return Err(VolitionError::BufferTooSmall {
                for_what: "GeometryBlock::materials",
                need: offset,
                avail: buf.len(),
            });
        }
        let (matlib, matlib_end) = MaterialsRearranged::from_bytes(buf, offset)?;
        offset = matlib_end;

        let mut meshes = Vec::new();
        for _ in 0..model_header.num_meshes {
            meshes.push(ChunkMesh::read(buf, &mut offset)?);
        }

        let remaining_data = buf
            .get(offset..)
            .ok_or(VolitionError::BufferTooSmall {
                for_what: "GeometryBlock::remaining_data",
                need: offset,
                avail: buf.len(),
            })?
            .to_vec();

        Ok((
            Self {
                texture_names,
                model_header,
                model_stubs,
                placements,
                unknown_records,
                model_pivots,
                collision_data,
                mesh_buffers,
                matlib,
                meshes,
                remaining_data,
            },
            offset,
        ))
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        self.to_bytes_at(0)
    }

    /// Serializes the block with alignment relative to `start_offset`.
    pub fn to_bytes_at(&self, start_offset: usize) -> Vec<u8> {
        let mut out = Vec::new();

        out.extend_from_slice(&(self.texture_names.len() as u32).to_le_bytes());
        out.extend(std::iter::repeat_n(0, self.texture_names.len() * 4));
        for name in &self.texture_names {
            out.extend_from_slice(name.as_bytes());
            out.push(0);
        }

        align_pad!(out, start_offset, 16);
        let mut model_header = self.model_header.clone();
        model_header.num_meshes = self.meshes.len() as u32;
        model_header.num_placements = self.placements.len() as u32;
        model_header.num_mesh_buffers = self.mesh_buffers.len() as u32;
        model_header.num_unknown_records = self.unknown_records.len() as u32;
        model_header.num_pivots = self.model_pivots.len() as u32;
        out.extend_from_slice(&model_header.to_bytes());

        align_pad!(out, start_offset, 16);
        for stub in &self.model_stubs {
            out.extend_from_slice(&stub.to_bytes());
        }

        align_pad!(out, start_offset, 16);
        for placement in &self.placements {
            out.extend_from_slice(&placement.to_bytes());
        }

        align_pad!(out, start_offset, 16);
        for record in &self.unknown_records {
            out.extend_from_slice(record);
        }

        align_pad!(out, start_offset, 16);
        for pivot in &self.model_pivots {
            out.extend_from_slice(&pivot.to_bytes());
        }

        align_pad!(out, start_offset, 16);
        out.extend_from_slice(&self.collision_data);

        for buffer in &self.mesh_buffers {
            out.extend_from_slice(&buffer.disk_header().to_bytes());
        }
        for buffer in &self.mesh_buffers {
            for vertex_header in &buffer.vertex_headers {
                out.extend_from_slice(&vertex_header.to_bytes());
            }
        }

        for buffer in &self.mesh_buffers {
            if buffer.header.mesh_type != MeshBufferType::Cpu as i16 {
                continue;
            }
            align_pad!(out, start_offset, 16);
            out.extend_from_slice(&buffer.vertex_data);
            align_pad!(out, start_offset, 16);
            for index in &buffer.indices {
                out.extend_from_slice(&index.to_le_bytes());
            }
        }

        align_pad!(out, start_offset, 16);
        let material_bytes = self.matlib.to_bytes(start_offset + out.len());
        out.extend_from_slice(&material_bytes);

        for mesh in &self.meshes {
            let mesh_offset = start_offset + out.len();
            out.extend_from_slice(&mesh.to_bytes_at(mesh_offset));
        }

        out.extend_from_slice(&self.remaining_data);
        out
    }
}

/// 1:1 from disk
#[derive(Debug, Clone, PartialEq, Eq)]
#[repr(C)]
pub struct ChunkModelHeader {
    pub num_meshes: u32,
    pub num_placements: u32,
    pub num_mesh_buffers: u32,
    pub num_unknown_records: u32,
    pub num_pivots: u32,
    pub reserved: [u32; 3],
}

impl ChunkModelHeader {
    pub const SIZE: usize = 0x20;

    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<Self>(buf)?;
        Ok(Self {
            num_meshes: read_u32_le(buf, 0x00),
            num_placements: read_u32_le(buf, 0x04),
            num_mesh_buffers: read_u32_le(buf, 0x08),
            num_unknown_records: read_u32_le(buf, 0x0c),
            num_pivots: read_u32_le(buf, 0x10),
            reserved: [
                read_u32_le(buf, 0x14),
                read_u32_le(buf, 0x18),
                read_u32_le(buf, 0x1c),
            ],
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        for value in [
            self.num_meshes,
            self.num_placements,
            self.num_mesh_buffers,
            self.num_unknown_records,
            self.num_pivots,
        ] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        for value in self.reserved {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes
    }
}

/// 1:1 from disk
#[derive(Debug, Clone, PartialEq, Eq)]
#[repr(C)]
pub struct ChunkModelStub {
    pub runtime_00: u32,
    pub unknown_record_count: u32,
    pub first_unknown_record: u32,
    pub pivot: u32,
    pub mesh_hash: u32,
    pub name_checksum: u32,
}

impl ChunkModelStub {
    pub const SIZE: usize = 0x18;

    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<Self>(buf)?;
        Ok(Self {
            runtime_00: read_u32_le(buf, 0x00),
            unknown_record_count: read_u32_le(buf, 0x04),
            first_unknown_record: read_u32_le(buf, 0x08),
            pivot: read_u32_le(buf, 0x0c),
            mesh_hash: read_u32_le(buf, 0x10),
            name_checksum: read_u32_le(buf, 0x14),
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        for value in [
            self.runtime_00,
            self.unknown_record_count,
            self.first_unknown_record,
            self.pivot,
            self.mesh_hash,
            self.name_checksum,
        ] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes
    }
}

/// 1:1 from disk
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ChunkPlacement {
    pub position: Vector,
    pub right: Vector,
    pub up: Vector,
    pub forward: Vector,
    pub unknown_30: [u8; 0x1c],
    pub unknown_4c: f32,
    pub unknown_50: u32,
    pub mesh_hash: u32,
    pub render_model: i32,
    pub unknown_5c: u32,
}

impl ChunkPlacement {
    pub const SIZE: usize = 0x60;

    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<Self>(buf)?;
        Ok(Self {
            position: Vector::from_bytes(buf)?,
            right: Vector::from_bytes(&buf[0x0c..])?,
            up: Vector::from_bytes(&buf[0x18..])?,
            forward: Vector::from_bytes(&buf[0x24..])?,
            unknown_30: read_bytes(buf, 0x30),
            unknown_4c: read_f32_le(buf, 0x4c),
            unknown_50: read_u32_le(buf, 0x50),
            mesh_hash: read_u32_le(buf, 0x54),
            render_model: read_i32_le(buf, 0x58),
            unknown_5c: read_u32_le(buf, 0x5c),
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        bytes.extend_from_slice(&self.position.to_bytes());
        bytes.extend_from_slice(&self.right.to_bytes());
        bytes.extend_from_slice(&self.up.to_bytes());
        bytes.extend_from_slice(&self.forward.to_bytes());
        bytes.extend_from_slice(&self.unknown_30);
        bytes.extend_from_slice(&self.unknown_4c.to_le_bytes());
        bytes.extend_from_slice(&self.unknown_50.to_le_bytes());
        bytes.extend_from_slice(&self.mesh_hash.to_le_bytes());
        bytes.extend_from_slice(&self.render_model.to_le_bytes());
        bytes.extend_from_slice(&self.unknown_5c.to_le_bytes());
        bytes
    }
}

/// 1:1 from disk
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ChunkModelPivot {
    pub offset: Vector,
    pub right: Vector,
    pub up: Vector,
    pub forward: Vector,
    pub pivot_type: u16,
    pub unknown_32: u16,
}

impl ChunkModelPivot {
    pub const SIZE: usize = 0x34;

    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<Self>(buf)?;
        Ok(Self {
            offset: Vector::from_bytes(buf)?,
            right: Vector::from_bytes(&buf[0x0c..])?,
            up: Vector::from_bytes(&buf[0x18..])?,
            forward: Vector::from_bytes(&buf[0x24..])?,
            pivot_type: read_u16_le(buf, 0x30),
            unknown_32: read_u16_le(buf, 0x32),
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        bytes.extend_from_slice(&self.offset.to_bytes());
        bytes.extend_from_slice(&self.right.to_bytes());
        bytes.extend_from_slice(&self.up.to_bytes());
        bytes.extend_from_slice(&self.forward.to_bytes());
        bytes.extend_from_slice(&self.pivot_type.to_le_bytes());
        bytes.extend_from_slice(&self.unknown_32.to_le_bytes());
        bytes
    }
}

#[derive(Debug, Clone)]
pub struct ChunkMeshBuffer {
    pub header: IndexBuffer,
    pub vertex_headers: Vec<VertexBuffer>,
    /// Concatenated CPU vertex data in `vertex_headers` order. Empty for GPU
    /// buffers, whose data lives in the GPU chunk.
    pub vertex_data: Vec<u8>,
    /// CPU indices. Empty for GPU buffers; their indices are in the GPU chunk.
    pub indices: Vec<u16>,
}

impl ChunkMeshBuffer {
    fn disk_header(&self) -> IndexBuffer {
        let mut header = self.header.clone();
        header.num_vertex_buffers = self.vertex_headers.len() as u16;
        if header.mesh_type == MeshBufferType::Cpu as i16 {
            header.num_indices = self.indices.len() as u32;
        }
        header
    }
}

#[derive(Debug, Clone)]
pub struct ChunkMesh {
    pub header: LodMeshHeader,
    pub mesh_header: Option<MeshHeader>,
    pub mesh_surfaces: Option<Vec<Surface>>,
    pub shadow_mesh_header: Option<MeshHeader>,
    pub shadow_mesh_surfaces: Option<Vec<Surface>>,
}

impl ChunkMesh {
    fn read(buf: &[u8], offset: &mut usize) -> Result<Self, VolitionError> {
        let header = LodMeshHeader::from_bytes(take(
            buf,
            offset,
            LodMeshHeader::SIZE,
            "ChunkMesh::header",
        )?)?;

        *offset = aligned(*offset, 16);
        let mesh_header = match header.ptr_geometry {
            -1 => Some(MeshHeader::from_bytes(take(
                buf,
                offset,
                MeshHeader::SIZE,
                "mesh_header",
            )?)?),
            0 => None,
            value => {
                return Err(VolitionError::UnexpectedValue {
                    desc: "ChunkMesh::ptr_layer_a must be 0 or -1",
                    got: value,
                });
            }
        };
        let shadow_mesh_header = match header.ptr_shadow_geometry {
            -1 => Some(MeshHeader::from_bytes(take(
                buf,
                offset,
                MeshHeader::SIZE,
                "shadow_mesh_header",
            )?)?),
            0 => None,
            value => {
                return Err(VolitionError::UnexpectedValue {
                    desc: "ChunkMesh::ptr_layer_b must be 0 or -1",
                    got: value,
                });
            }
        };

        let mesh_surfaces = match mesh_header.as_ref() {
            Some(header) => Some(header.read_surfaces(buf, offset)?),
            None => None,
        };

        let shadow_mesh_surfaces = match shadow_mesh_header.as_ref() {
            Some(header) => Some(header.read_surfaces(buf, offset)?),
            None => None,
        };

        Ok(Self {
            header,
            mesh_header,
            mesh_surfaces,
            shadow_mesh_header,
            shadow_mesh_surfaces,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        self.to_bytes_at(0)
    }

    pub fn to_bytes_at(&self, start_offset: usize) -> Vec<u8> {
        let mut out = Vec::new();
        let mut header = self.header.clone();
        header.ptr_geometry = if self.mesh_header.is_some() { -1 } else { 0 };
        header.ptr_shadow_geometry = if self.shadow_mesh_header.is_some() {
            -1
        } else {
            0
        };
        out.extend_from_slice(&header.to_bytes());

        align_pad!(out, start_offset, 16);
        if let Some(header) = &self.mesh_header {
            out.extend_from_slice(&header.to_bytes());
        }
        if let Some(header) = &self.shadow_mesh_header {
            out.extend_from_slice(&header.to_bytes());
        }
        if let Some(surfaces) = &self.mesh_surfaces {
            for surface in surfaces {
                out.extend_from_slice(&surface.to_bytes());
            }
        }
        if let Some(surfaces) = &self.shadow_mesh_surfaces {
            for surface in surfaces {
                out.extend_from_slice(&surface.to_bytes());
            }
        }
        out
    }
}

fn read_u32(buf: &[u8], offset: &mut usize, for_what: &'static str) -> Result<u32, VolitionError> {
    let data = take(buf, offset, 4, for_what)?;
    Ok(u32::from_le_bytes(data.try_into().unwrap()))
}

fn read_i32(buf: &[u8], offset: &mut usize, for_what: &'static str) -> Result<i32, VolitionError> {
    let data = take(buf, offset, 4, for_what)?;
    Ok(i32::from_le_bytes(data.try_into().unwrap()))
}

fn take_repeated<'a>(
    buf: &'a [u8],
    offset: &mut usize,
    count: usize,
    item_size: usize,
    for_what: &'static str,
) -> Result<&'a [u8], VolitionError> {
    let len = count
        .checked_mul(item_size)
        .ok_or(VolitionError::BufferTooSmall {
            for_what,
            need: usize::MAX,
            avail: buf.len(),
        })?;
    take(buf, offset, len, for_what)
}

fn skip_collision(buf: &[u8], offset: &mut usize) -> Result<(), VolitionError> {
    let num_vertices = read_u32(buf, offset, "Collision::num_vertices")? as usize;
    take_repeated(
        buf,
        offset,
        num_vertices,
        Vector::SIZE,
        "Collision::vertices",
    )?;

    *offset = aligned(*offset, 4);
    let num_buckets = read_u32(buf, offset, "Collision::num_buckets")? as usize;
    take_repeated(buf, offset, num_buckets, 3, "Collision::buckets")?;

    *offset = aligned(*offset, 4);
    let num_records = read_u32(buf, offset, "Collision::num_records")? as usize;
    take_repeated(buf, offset, num_records, 4, "Collision::records")?;

    *offset = aligned(*offset, 4);
    let num_properties = read_u32(buf, offset, "Collision::num_properties")? as usize;
    take_repeated(buf, offset, num_properties, 12, "Collision::properties")?;

    *offset = aligned(*offset, 16);
    let mopp_len = read_u32(buf, offset, "Collision::mopp_len")? as usize;
    *offset = aligned(*offset, 16);
    take_repeated(buf, offset, mopp_len, 1, "Collision::mopp")?;

    *offset = aligned(*offset, 4);
    take(buf, offset, 24, "Collision::area_bounds")?;
    *offset = aligned(*offset, 16);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(not(feature = "no_gamedata"))]
    use crate::Chunk;
    use crate::{AABB, MeshHeader, Surface};
    #[cfg(not(feature = "no_gamedata"))]
    use std::path::PathBuf;

    #[test]
    fn fixed_header_sizes() {
        assert_eq!(size_of::<ChunkModelHeader>(), ChunkModelHeader::SIZE);
        assert_eq!(size_of::<ChunkModelStub>(), ChunkModelStub::SIZE);
        assert_eq!(size_of::<ChunkPlacement>(), ChunkPlacement::SIZE);
        assert_eq!(size_of::<ChunkModelPivot>(), ChunkModelPivot::SIZE);
        assert_eq!(size_of::<LodMeshHeader>(), LodMeshHeader::SIZE);
        assert_eq!(size_of::<MeshHeader>(), MeshHeader::SIZE);
    }

    fn empty_block_bytes() -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.resize(16, 0);
        bytes.extend_from_slice(&[0_u8; ChunkModelHeader::SIZE]);
        bytes.resize(48, 0);

        bytes.extend_from_slice(&[0_u8; 16]);
        bytes.resize(64, 0);
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.resize(80, 0);
        bytes.resize(104, 0);
        bytes.resize(112, 0);

        bytes.extend_from_slice(&[0_u8; 0x24]);
        bytes.resize(160, 0);
        bytes
    }

    #[test]
    fn empty_geometry_block_cycle() {
        let bytes = empty_block_bytes();
        let (geometry, end) = ChunkGeometry::from_bytes(&bytes, 0).unwrap();
        assert_eq!(end, 160);
        assert_eq!(geometry.to_bytes(), bytes);

        let embedded = geometry.to_bytes_at(4);
        let mut prefixed = vec![0xaa; 4];
        prefixed.extend_from_slice(&embedded);
        let (geometry, end) = ChunkGeometry::from_bytes(&prefixed, 4).unwrap();
        assert_eq!(end, prefixed.len());
        assert_eq!(geometry.to_bytes_at(4), embedded);
    }

    #[test]
    fn populated_geometry_block_cycle() {
        let (mut geometry, _) = ChunkGeometry::from_bytes(&empty_block_bytes(), 0).unwrap();
        geometry.texture_names = vec!["test.tga".to_string()];
        geometry.model_stubs.push(ChunkModelStub {
            runtime_00: 1,
            unknown_record_count: 2,
            first_unknown_record: 3,
            pivot: 1,
            mesh_hash: 4,
            name_checksum: 5,
        });
        geometry.placements.push(ChunkPlacement {
            position: Vector {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            right: Vector::ONE,
            up: Vector::ZERO,
            forward: Vector::ZERO,
            unknown_30: [0x11; 0x1c],
            unknown_4c: 1.0,
            unknown_50: 2,
            mesh_hash: 3,
            render_model: 0,
            unknown_5c: 4,
        });
        geometry.unknown_records.push([0x5a; 0x64]);
        geometry.model_pivots.push(ChunkModelPivot {
            offset: Vector::ZERO,
            right: Vector::ONE,
            up: Vector::ZERO,
            forward: Vector::ZERO,
            pivot_type: 1,
            unknown_32: 2,
        });

        let vertex_header = VertexBuffer {
            attributes: 0,
            num_uv_channels: 0,
            stride: 12,
            num_vertices: 3,
            ptr_render_data: -1,
            unk_0c: 0,
        };
        let mut vertex_data = Vec::new();
        for i in 0..3 {
            vertex_data.extend_from_slice(
                &Vector {
                    x: i as f32,
                    y: i as f32 + 1.0,
                    z: i as f32 + 2.0,
                }
                .to_bytes(),
            );
        }
        geometry.mesh_buffers.push(ChunkMeshBuffer {
            header: IndexBuffer {
                mesh_type: MeshBufferType::Cpu as i16,
                num_vertex_buffers: 1,
                num_indices: 3,
                runtime_08: -1,
                runtime_0c: -1,
                runtime_10: 0,
            },
            vertex_headers: vec![vertex_header],
            vertex_data,
            indices: vec![0, 1, 2],
        });

        let mesh_header = Some(MeshHeader {
            flags: 0,
            num_surfaces: 1,
            ptr_04: -1,
            ptr_08: 0,
            unk_0c: 0,
        });
        let mesh_surfaces = Some(vec![Surface {
            vbuf: 0,
            start_index: 0,
            start_vertex: 0,
            num_indices: 3,
            material: 0,
        }]);

        geometry.meshes.push(ChunkMesh {
            header: LodMeshHeader {
                bbox: AABB {
                    min: Vector::ZERO,
                    max: Vector::ONE,
                },
                flags: 0,
                num_lods: 1,
                ptr_geometry: -1,
                ptr_shadow_geometry: 0,
            },
            mesh_header,
            mesh_surfaces,
            shadow_mesh_header: None,
            shadow_mesh_surfaces: None,
        });

        let bytes = geometry.to_bytes();
        let (parsed, end) = ChunkGeometry::from_bytes(&bytes, 0).unwrap();
        assert_eq!(end, bytes.len());
        assert_eq!(parsed.to_bytes(), bytes);
        assert_eq!(parsed.texture_names, geometry.texture_names);
        assert_eq!(parsed.model_stubs.len(), 1);
        assert_eq!(parsed.placements.len(), 1);
        assert_eq!(parsed.unknown_records.len(), 1);
        assert_eq!(parsed.model_pivots.len(), 1);
        assert_eq!(parsed.mesh_buffers.len(), 1);
        assert_eq!(parsed.meshes.len(), 1);
        assert_eq!(parsed.meshes[0].mesh_surfaces.as_ref().unwrap().len(), 1);
    }

    #[cfg(not(feature = "no_gamedata"))]
    #[test]
    fn cycle_every_geometry_block() {
        let samples_paths = [
            PathBuf::from("../../samples/patch"),
            PathBuf::from("../../samples/chunks1_extracted"),
            PathBuf::from("../../samples/chunks2_extracted"),
            PathBuf::from("../../samples/chunks3_extracted"),
            PathBuf::from("../../samples/city_load_extracted"),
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
                let geometry = chunk.static_geometry().unwrap();
                let out_buf = geometry.to_bytes();
                num_tested += 1;
                if out_buf != chunk.static_geom {
                    num_failed += 1;
                    println!("ERR: {path:?}");
                    println!(
                        "exp len: {:X}, got len: {:X}",
                        chunk.static_geom.len(),
                        out_buf.len()
                    );
                }
            }
        }
        println!("num_tested: {num_tested}, num_failed: {num_failed}");
        assert!(num_tested > 0);
        assert_eq!(num_failed, 0);
    }
}
