// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use crate::AABB;
use crate::VolitionError;
use crate::util::*;

pub const MAX_SURFACES: u16 = 100;
pub const MAX_LODS: u32 = 100;
pub const MAX_UVS: u8 = 4;
pub const V_ATTR_FLAG_BONES: u8 = 1;
pub const V_ATTR_FLAG_NORMAL: u8 = 2;
pub const V_ATTR_FLAG_UNK: u8 = 4; // maybe morph

/// Rearranged for editability.
#[derive(Debug, Clone)]
pub struct LodMeshData {
    /// Headers for rendered geometry that lives in VRAM
    pub mesh: Mesh,
    /// Headers for shadow geometry, which lives in work RAM
    /// If a model uses shadow meshes, every lod has it.
    /// Number of surfaces matches rendered surfaces within the same lod.
    /// Always has exactly one vertex buffer.
    /// Only possible attribute is bones.
    pub shadow_mesh: Option<Mesh>,
    /// Shadow vertex buffer. Empty if no shadows.
    /// Format is always 3xf32 coords only
    pub shadow_vbuf: Vec<u8>,
    /// Shadow index buffer. Empty if no shadows.
    /// Format is always u16 tri-strip
    pub shadow_ibuf: Vec<u8>,
}

/// 1:1 from disk
/// Model with multiple lods
#[derive(Debug, Clone)]
#[repr(C)]
pub struct LodMeshHeader {
    pub bbox: AABB,
    pub flags: i32,
    pub num_lods: u32,
    /// Always -1
    pub ptr_geometry: i32,
    /// -1 if shadows, 0 if no shadows
    pub ptr_shadow_geometry: i32,
}

impl LodMeshHeader {
    pub const SIZE: usize = 0x28;

    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<Self>(buf)?;

        let num_lods = read_u32_le(buf, 0x1c);
        if num_lods > MAX_LODS {
            return Err(VolitionError::ValueTooHigh {
                field: "MeshHeader::num_lods",
                max: MAX_LODS as usize,
                got: num_lods as usize,
            });
        }

        if num_lods == 0 {
            return Err(VolitionError::UnexpectedValue {
                desc: "MeshHeader::num_lods cannot be zero",
                got: num_lods as i32,
            });
        }

        let ptr_geometry = read_i32_le(buf, 0x20);
        if ptr_geometry != -1 {
            return Err(VolitionError::ExpectedExactValue {
                field: "MeshHeader::ptr_geometry",
                expected: -1,
                got: ptr_geometry,
            });
        }

        let ptr_shadow_geometry = read_i32_le(buf, 0x24);
        if ![0, -1].contains(&ptr_shadow_geometry) {
            return Err(VolitionError::UnexpectedValue {
                desc: "MeshHeader::ptr_shadow_geometry should be either -1 or 0",
                got: ptr_shadow_geometry,
            });
        }

        Ok(Self {
            bbox: AABB::from_bytes(buf)?,
            flags: read_i32_le(buf, 0x18),
            num_lods,
            ptr_geometry,
            ptr_shadow_geometry,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        bytes.extend_from_slice(&self.bbox.to_bytes());
        bytes.extend_from_slice(&self.flags.to_le_bytes());
        bytes.extend_from_slice(&self.num_lods.to_le_bytes());
        bytes.extend_from_slice(&self.ptr_geometry.to_le_bytes());
        bytes.extend_from_slice(&self.ptr_shadow_geometry.to_le_bytes());
        bytes
    }

    pub const fn has_shadow_meshes(&self) -> bool {
        self.ptr_shadow_geometry == -1
    }

    /// Returns (render_data, shadow_data, end_offset).
    pub fn read_headers_and_surfaces(
        &self,
        buf: &[u8],
        start_offset: usize,
    ) -> Result<
        (
            Vec<(MeshHeader, Vec<Surface>)>,
            Vec<Option<(MeshHeader, Vec<Surface>)>>,
            usize,
        ),
        VolitionError,
    > {
        let mut offset = aligned(start_offset, 16);
        let num_lods = self.num_lods as usize;

        let mut render_headers = Vec::with_capacity(num_lods);
        for _ in 0..num_lods {
            render_headers.push(MeshHeader::from_bytes(&buf[offset..])?);
            offset += MeshHeader::SIZE;
        }

        let shadow_headers = if self.has_shadow_meshes() {
            let mut headers = Vec::with_capacity(num_lods);
            for _ in 0..num_lods {
                headers.push(Some(MeshHeader::from_bytes(&buf[offset..])?));
                offset += MeshHeader::SIZE;
            }
            headers
        } else {
            vec![None; num_lods]
        };

        let mut ret_render = Vec::with_capacity(num_lods);
        let mut ret_shadow = Vec::with_capacity(num_lods);

        for (ghead, chead) in render_headers.into_iter().zip(shadow_headers) {
            let g_surfs = ghead.read_surfaces(buf, offset)?;
            offset += ghead.num_surfaces as usize * Surface::SIZE;
            let g = (ghead, g_surfs);

            let c = if let Some(header) = chead {
                let surfaces = header.read_surfaces(buf, offset)?;
                offset += header.num_surfaces as usize * Surface::SIZE;
                for surf in &surfaces {
                    if surf.vbuf != 0 {
                        return Err(VolitionError::ExpectedExactValue {
                            field: "Surface::vbuf (shadow mesh)",
                            expected: 0,
                            got: surf.vbuf as i32,
                        });
                    }
                }
                Some((header, surfaces))
            } else {
                None
            };

            ret_render.push(g);
            ret_shadow.push(c);
        }

        Ok((ret_render, ret_shadow, offset))
    }

    /// Reads index/vertex buffers from buf
    /// Returns (LodMeshData vec, end_offset).
    pub fn read_buffers(
        &self,
        buf: &[u8],
        start_offset: usize,
        render: Vec<(MeshHeader, Vec<Surface>)>,
        shadow: Vec<Option<(MeshHeader, Vec<Surface>)>>,
    ) -> Result<(Vec<LodMeshData>, usize), VolitionError> {
        let mut offset = start_offset;
        let num_lods = self.num_lods as usize;
        let mut meshes: Vec<LodMeshData> = Vec::with_capacity(num_lods);

        for (gdata, cdata) in render.into_iter().zip(shadow) {
            let mesh = {
                let (surface_header, surfaces) = gdata;

                offset = aligned(offset, 4);
                let index_header = IndexBuffer::from_bytes(&buf[offset..])?;
                let num_vertex_buffers = index_header.num_vertex_buffers as usize;
                offset += IndexBuffer::SIZE;

                if index_header.mesh_type != 0 {
                    return Err(VolitionError::ExpectedExactValue {
                        field: "MeshData::mesh_type",
                        expected: 0,
                        got: index_header.mesh_type as i32,
                    });
                }

                let mut vertex_headers = Vec::with_capacity(num_vertex_buffers);
                for _ in 0..index_header.num_vertex_buffers {
                    vertex_headers.push(VertexBuffer::from_bytes(&buf[offset..])?);
                    offset += VertexBuffer::SIZE;
                }

                Mesh {
                    header: surface_header,
                    surfaces,
                    index_header,
                    vertex_headers,
                }
            };

            let shadow_mesh = if let Some((surface_header, surfaces)) = cdata {
                offset = aligned(offset, 4);
                let index_header = IndexBuffer::from_bytes(&buf[offset..])?;

                let num_vertex_buffers = index_header.num_vertex_buffers as usize;
                if num_vertex_buffers != 1 {
                    return Err(VolitionError::ExpectedExactValue {
                        field: "IndexBufferHeader::num_vertex_buffers (shadow mesh)",
                        expected: 1,
                        got: num_vertex_buffers as i32,
                    });
                }

                offset += IndexBuffer::SIZE;

                if index_header.mesh_type != 7 {
                    return Err(VolitionError::ExpectedExactValue {
                        field: "MeshData::mesh_type (shadow mesh)",
                        expected: 7,
                        got: index_header.mesh_type as i32,
                    });
                }

                let mut vertex_headers = Vec::with_capacity(num_vertex_buffers);
                for _ in 0..index_header.num_vertex_buffers {
                    let vertex_header = VertexBuffer::from_bytes(&buf[offset..])?;

                    if vertex_header.has_normals() {
                        return Err(VolitionError::UnexpectedValue {
                            desc: "VertexBufferHeader::attributes shouldn't have normals (shadow mesh)",
                            got: vertex_header.attributes as i32,
                        });
                    }

                    if vertex_header.has_unk_attr() {
                        return Err(VolitionError::UnexpectedValue {
                            desc: "VertexBufferHeader::attributes shouldn't have unk_attr (shadow mesh)",
                            got: vertex_header.attributes as i32,
                        });
                    }

                    if vertex_header.num_uv_channels != 0 {
                        return Err(VolitionError::ExpectedExactValue {
                            field: "VertexBufferHeader::num_uvs (shadow mesh)",
                            expected: 0,
                            got: vertex_header.num_uv_channels as i32,
                        });
                    }

                    vertex_headers.push(vertex_header);
                    offset += VertexBuffer::SIZE;
                }

                Some(Mesh {
                    header: surface_header,
                    surfaces,
                    index_header,
                    vertex_headers,
                })
            } else {
                None
            };

            let (shadow_vbuf, shadow_ibuf) = if let Some(mesh) = &shadow_mesh {
                let num_indices = mesh.index_header.num_indices as usize;

                offset = aligned(offset, 16);
                let mut len_shadow_vbuf = 0;
                for vhead in &mesh.vertex_headers {
                    len_shadow_vbuf += vhead.num_vertices as usize * vhead.stride as usize;
                    len_shadow_vbuf = aligned(len_shadow_vbuf, 16);
                }
                let shadow_vbuf = buf[offset..(offset + len_shadow_vbuf)].to_vec();
                offset += len_shadow_vbuf;

                let len_shadow_ibuf = num_indices * 2;
                let shadow_ibuf = buf[offset..(offset + len_shadow_ibuf)].to_vec();
                offset += len_shadow_ibuf;

                (shadow_vbuf, shadow_ibuf)
            } else {
                (vec![], vec![])
            };

            meshes.push(LodMeshData {
                mesh,
                shadow_mesh,
                shadow_vbuf,
                shadow_ibuf,
            });
        }
        Ok((meshes, offset))
    }
}

/// 1:1 from disk
#[derive(Debug, Clone)]
#[repr(C)]
pub struct LodMeshHeaderExt {
    /// -1 if exists
    pub ptr_unk_a: i32,
    /// -1 if exists
    pub ptr_unk_b: i32,
    /// Number of entries per lod
    pub num_unk_b: u16,
    pub num_unk_c: u16,
    /// Always -1
    pub ptr_unk_c: i32,
    /// -1 if exists
    pub ptr_unk_d: i32,
}

impl LodMeshHeaderExt {
    pub const SIZE: usize = 0x14;

    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<Self>(buf)?;
        Ok(Self {
            ptr_unk_a: read_i32_le(buf, 0x0),
            ptr_unk_b: read_i32_le(buf, 0x4),
            num_unk_b: read_u16_le(buf, 0x8),
            num_unk_c: read_u16_le(buf, 0xa),
            ptr_unk_c: read_i32_le(buf, 0xc),
            ptr_unk_d: read_i32_le(buf, 0x10),
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        bytes.extend_from_slice(&self.ptr_unk_a.to_le_bytes());
        bytes.extend_from_slice(&self.ptr_unk_b.to_le_bytes());
        bytes.extend_from_slice(&self.num_unk_b.to_le_bytes());
        bytes.extend_from_slice(&self.num_unk_c.to_le_bytes());
        bytes.extend_from_slice(&self.ptr_unk_c.to_le_bytes());
        bytes.extend_from_slice(&self.ptr_unk_d.to_le_bytes());
        bytes
    }

    /// Returns (LodMeshExtData, end_offset).
    pub fn read_data(
        &self,
        num_lods: usize,
        buf: &[u8],
        start_offset: usize,
    ) -> Result<(LodMeshExtData, usize), VolitionError> {
        let mut offset = aligned(start_offset, 4);
        let mut unk_c = Vec::with_capacity(self.num_unk_c as usize);
        for _ in 0..self.num_unk_c {
            check_fits_buf::<[u8; ExtUnkC::SIZE]>(&buf[offset..])?;
            unk_c.push(ExtUnkC::from_bytes(&buf[offset..])?);
            offset += ExtUnkC::SIZE;
        }
        offset = aligned(offset, 4);
        for c in &mut unk_c {
            for _ in 0..c.num_entries {
                check_fits_buf::<[u8; 16]>(&buf[offset..])?;
                c.entries.push(ExtUnkCEntry {
                    texture_idx: read_i32_le(buf, offset),
                    unk_04: read_bytes(buf, offset + 4),
                });
                offset += 16;
            }
        }

        let unk_b = if self.ptr_unk_b != 0 {
            offset = aligned(offset, 4);
            let mut lods = Vec::with_capacity(num_lods);
            for _ in 0..num_lods {
                lods.push(read_i32_le(buf, offset));
                offset += 4;
            }
            let mut ret = Vec::with_capacity(num_lods);
            for ptr in lods {
                offset = aligned(offset, 4);
                let mut entries = Vec::with_capacity(self.num_unk_b as usize);
                for _ in 0..self.num_unk_b {
                    check_fits_buf::<[u8; ExtUnkB::SIZE]>(&buf[offset..])?;
                    entries.push(ExtUnkB::from_bytes(&buf[offset..])?);
                    offset += ExtUnkB::SIZE;
                }
                for b in &mut entries {
                    offset = aligned(offset, 4);
                    for _ in 0..b.num_entries {
                        check_fits_buf::<[u8; 16]>(&buf[offset..])?;
                        b.entries.push(read_bytes(buf, offset));
                        offset += 16;
                    }
                }
                ret.push(ExtUnkBLod { ptr, entries });
            }
            Some(ret)
        } else {
            None
        };

        let unk_a = if self.ptr_unk_a != 0 {
            offset = aligned(offset, 4);
            let mut ret = Vec::with_capacity(num_lods);
            for _ in 0..num_lods {
                check_fits_buf::<[u8; 8]>(&buf[offset..])?;
                ret.push(ExtUnkA {
                    num_entries: read_u16_le(buf, offset),
                    unk_02: read_u16_le(buf, offset + 2),
                    ptr: read_i32_le(buf, offset + 4),
                    entries: vec![],
                });
                offset += 8;
            }
            for a in &mut ret {
                offset = aligned(offset, 4);
                for _ in 0..a.num_entries {
                    check_fits_buf::<[u8; 8]>(&buf[offset..])?;
                    a.entries.push(read_bytes(buf, offset));
                    offset += 8;
                }
            }
            Some(ret)
        } else {
            None
        };

        let unk_d = if self.ptr_unk_d != 0 {
            offset = aligned(offset, 4);
            let mut ret = Vec::with_capacity(num_lods);
            for _ in 0..num_lods {
                check_fits_buf::<[u8; 8]>(&buf[offset..])?;
                let num_indices = read_i32_le(buf, offset);
                if num_indices < 0 {
                    return Err(VolitionError::UnexpectedValue {
                        desc: "ExtUnkD::num_indices can't be negative",
                        got: num_indices,
                    });
                }
                ret.push(ExtUnkD {
                    num_indices,
                    ptr: read_i32_le(buf, offset + 4),
                    indices: vec![],
                });
                offset += 8;
            }
            for d in &mut ret {
                offset = aligned(offset, 16);
                check_fits_buf::<u16>(&buf[offset..])?;
                for _ in 0..d.num_indices {
                    d.indices.push(read_u16_le(buf, offset));
                    offset += 2;
                }
            }
            Some(ret)
        } else {
            None
        };

        Ok((
            LodMeshExtData {
                unk_c,
                unk_b,
                unk_a,
                unk_d,
            },
            offset,
        ))
    }
}

/// Rearranged for editability.
#[derive(Debug, Clone)]
pub struct LodMeshExtData {
    pub unk_c: Vec<ExtUnkC>,
    /// Per lod
    pub unk_b: Option<Vec<ExtUnkBLod>>,
    /// Per lod
    pub unk_a: Option<Vec<ExtUnkA>>,
    /// Per lod
    pub unk_d: Option<Vec<ExtUnkD>>,
}

impl LodMeshExtData {
    pub fn to_bytes(&self, start_offset: usize) -> Vec<u8> {
        let mut out = Vec::new();

        align_pad!(out, start_offset, 4);
        for c in &self.unk_c {
            out.extend_from_slice(&c.to_bytes());
        }
        align_pad!(out, start_offset, 4);
        for c in &self.unk_c {
            for entry in &c.entries {
                out.extend_from_slice(&entry.texture_idx.to_le_bytes());
                out.extend_from_slice(&entry.unk_04);
            }
        }

        if let Some(unk_b) = &self.unk_b {
            align_pad!(out, start_offset, 4);
            for lod in unk_b {
                out.extend_from_slice(&lod.ptr.to_le_bytes());
            }
            for lod in unk_b {
                align_pad!(out, start_offset, 4);
                for b in &lod.entries {
                    out.extend_from_slice(&b.to_bytes());
                }
                for b in &lod.entries {
                    align_pad!(out, start_offset, 4);
                    for entry in &b.entries {
                        out.extend_from_slice(entry);
                    }
                }
            }
        }

        if let Some(unk_a) = &self.unk_a {
            align_pad!(out, start_offset, 4);
            for a in unk_a {
                out.extend_from_slice(&a.num_entries.to_le_bytes());
                out.extend_from_slice(&a.unk_02.to_le_bytes());
                out.extend_from_slice(&a.ptr.to_le_bytes());
            }
            for a in unk_a {
                align_pad!(out, start_offset, 4);
                for entry in &a.entries {
                    out.extend_from_slice(entry);
                }
            }
        }

        if let Some(unk_d) = &self.unk_d {
            align_pad!(out, start_offset, 4);
            for d in unk_d {
                out.extend_from_slice(&d.num_indices.to_le_bytes());
                out.extend_from_slice(&d.ptr.to_le_bytes());
            }
            for d in unk_d {
                align_pad!(out, start_offset, 16);
                for idx in &d.indices {
                    out.extend_from_slice(&idx.to_le_bytes());
                }
            }
        }

        out
    }
}

/// Header 1:1 from disk, followed by `entries`.
#[derive(Debug, Clone)]
pub struct ExtUnkC {
    pub unk_00: u32,
    pub unk_04: u32,
    pub flags: u8,
    pub unk_09: u8,
    pub num_entries: u16,
    /// Always -1 on disk
    pub ptr_entries: i32,
    pub entries: Vec<ExtUnkCEntry>,
}

impl ExtUnkC {
    pub const SIZE: usize = 0x10;

    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<[u8; Self::SIZE]>(buf)?;
        Ok(Self {
            unk_00: read_u32_le(buf, 0x0),
            unk_04: read_u32_le(buf, 0x4),
            flags: buf[0x8],
            unk_09: buf[0x9],
            num_entries: read_u16_le(buf, 0xa),
            ptr_entries: read_i32_le(buf, 0xc),
            entries: vec![],
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        bytes.extend_from_slice(&self.unk_00.to_le_bytes());
        bytes.extend_from_slice(&self.unk_04.to_le_bytes());
        bytes.push(self.flags);
        bytes.push(self.unk_09);
        bytes.extend_from_slice(&self.num_entries.to_le_bytes());
        bytes.extend_from_slice(&self.ptr_entries.to_le_bytes());
        bytes
    }
}

/// 1:1 from disk
#[repr(C)]
#[derive(Debug, Clone)]
pub struct ExtUnkCEntry {
    pub texture_idx: i32,
    pub unk_04: [u8; 12],
}

/// Rearranged for editability.
#[derive(Debug, Clone)]
pub struct ExtUnkBLod {
    /// Always -1
    pub ptr: i32,
    pub entries: Vec<ExtUnkB>,
}

/// Header 1:1 from disk, followed by `entries`.
#[derive(Debug, Clone)]
pub struct ExtUnkB {
    pub unk_00: u32,
    /// Always -1
    pub ptr_entries: i32,
    pub num_entries: u16,
    pub unk_0a: u16,
    pub entries: Vec<[u8; 16]>,
}

impl ExtUnkB {
    pub const SIZE: usize = 0xc;

    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<[u8; Self::SIZE]>(buf)?;
        Ok(Self {
            unk_00: read_u32_le(buf, 0x0),
            ptr_entries: read_i32_le(buf, 0x4),
            num_entries: read_u16_le(buf, 0x8),
            unk_0a: read_u16_le(buf, 0xa),
            entries: vec![],
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        bytes.extend_from_slice(&self.unk_00.to_le_bytes());
        bytes.extend_from_slice(&self.ptr_entries.to_le_bytes());
        bytes.extend_from_slice(&self.num_entries.to_le_bytes());
        bytes.extend_from_slice(&self.unk_0a.to_le_bytes());
        bytes
    }
}

/// Header 1:1 from disk, followed by `entries`.
#[derive(Debug, Clone)]
pub struct ExtUnkA {
    pub num_entries: u16,
    pub unk_02: u16,
    /// Always -1
    pub ptr: i32,
    pub entries: Vec<[u8; 8]>,
}

/// Header 1:1 from disk, followed by `indices`.
#[derive(Debug, Clone)]
pub struct ExtUnkD {
    pub num_indices: i32,
    /// Always -1
    pub ptr: i32,
    pub indices: Vec<u16>,
}

/// Rearranged for editability.
#[derive(Debug, Clone)]
pub struct Mesh {
    pub header: MeshHeader,
    pub surfaces: Vec<Surface>,
    pub index_header: IndexBuffer,
    pub vertex_headers: Vec<VertexBuffer>,
}

/// 1:1 from disk
#[derive(Debug, Clone)]
#[repr(C)]
pub struct MeshHeader {
    pub unk_00: i16,
    pub num_surfaces: u16,
    /// Always -1
    pub ptr_04: i32,
    /// Always 0 | -1
    pub ptr_08: i32,
    /// Always 0
    pub unk_0c: i32,
}

impl MeshHeader {
    pub const SIZE: usize = 0x10;

    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<Self>(buf)?;

        let num_surfaces = read_u16_le(buf, 0x2);
        if num_surfaces > MAX_SURFACES {
            return Err(VolitionError::ValueTooHigh {
                field: "GeometryHeader::num_surfaces",
                max: MAX_SURFACES as usize,
                got: num_surfaces as usize,
            });
        }

        let ptr_04 = read_i32_le(buf, 0x4);
        if ptr_04 != -1 {
            return Err(VolitionError::ExpectedExactValue {
                field: "GeometryHeader::unk_04",
                expected: -1,
                got: ptr_04,
            });
        }

        let ptr_08 = read_i32_le(buf, 0x8);
        if ![0, -1].contains(&ptr_08) {
            return Err(VolitionError::UnexpectedValue {
                desc: "GeometryHeader::unk_08  should be either -1 or 0",
                got: ptr_08,
            });
        }

        let unk_0c = read_i32_le(buf, 0xc);
        if unk_0c != 0 {
            return Err(VolitionError::ExpectedExactValue {
                field: "GeometryHeader::unk_0c",
                expected: 0,
                got: unk_0c,
            });
        }

        Ok(Self {
            unk_00: read_i16_le(buf, 0x0),
            num_surfaces,
            ptr_04,
            ptr_08,
            unk_0c,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        bytes.extend_from_slice(&self.unk_00.to_le_bytes());
        bytes.extend_from_slice(&self.num_surfaces.to_le_bytes());
        bytes.extend_from_slice(&(-1_i32).to_le_bytes());
        bytes.extend_from_slice(&(-1_i32).to_le_bytes());
        bytes.extend_from_slice(&0_i32.to_le_bytes());
        bytes
    }

    pub fn read_surfaces(&self, buf: &[u8], offset: usize) -> Result<Vec<Surface>, VolitionError> {
        let num_surfaces = self.num_surfaces as usize;
        let mut surfaces = Vec::with_capacity(num_surfaces);
        for i in 0..num_surfaces {
            surfaces.push(Surface::from_bytes(&buf[offset + i * Surface::SIZE..])?);
        }
        Ok(surfaces)
    }
}

/// 1:1 from disk
#[derive(Debug, Clone)]
#[repr(C)]
pub struct Surface {
    /// Which vertex buffer to use
    pub vbuf: u32,
    /// First index
    pub start_index: u32,
    /// First vertex
    pub start_vertex: u32,
    pub num_indices: u16,
    pub material: u16,
}

impl Surface {
    pub const SIZE: usize = 0x10;

    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<Self>(buf)?;
        Ok(Self {
            vbuf: read_u32_le(buf, 0x0),
            start_index: read_u32_le(buf, 0x4),
            start_vertex: read_u32_le(buf, 0x8),
            num_indices: read_u16_le(buf, 0xc),
            material: read_u16_le(buf, 0xe),
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        bytes.extend_from_slice(&self.vbuf.to_le_bytes());
        bytes.extend_from_slice(&self.start_index.to_le_bytes());
        bytes.extend_from_slice(&self.start_vertex.to_le_bytes());
        bytes.extend_from_slice(&self.num_indices.to_le_bytes());
        bytes.extend_from_slice(&self.material.to_le_bytes());
        bytes
    }
}

/// 1:1 from disk
#[derive(Debug, Clone)]
#[repr(C)]
pub struct IndexBuffer {
    pub mesh_type: i16,
    pub num_vertex_buffers: u16,
    pub num_indices: u32,
    /// Always -1
    pub runtime_08: i32,
    /// Always -1
    pub runtime_0c: i32,
    /// Always 0
    pub runtime_10: u32,
}

impl IndexBuffer {
    pub const SIZE: usize = 0x14;

    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<Self>(buf)?;

        let runtime_08 = read_i32_le(buf, 0x8);
        if runtime_08 != -1 {
            return Err(VolitionError::ExpectedExactValue {
                field: "IndexBuffer::runtime_08",
                expected: -1,
                got: runtime_08,
            });
        }

        let runtime_0c = read_i32_le(buf, 0xc);
        if runtime_0c != -1 {
            return Err(VolitionError::ExpectedExactValue {
                field: "IndexBuffer::runtime_0c",
                expected: -1,
                got: runtime_0c,
            });
        }

        let runtime_10 = read_u32_le(buf, 0x10);
        if runtime_10 != 0 {
            return Err(VolitionError::ExpectedExactValue {
                field: "IndexBuffer::runtime_10",
                expected: 0,
                got: runtime_10 as i32,
            });
        }

        Ok(Self {
            mesh_type: read_i16_le(buf, 0x0),
            num_vertex_buffers: read_u16_le(buf, 0x2),
            num_indices: read_u32_le(buf, 0x4),
            runtime_08,
            runtime_0c,
            runtime_10,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        bytes.extend_from_slice(&self.mesh_type.to_le_bytes());
        bytes.extend_from_slice(&self.num_vertex_buffers.to_le_bytes());
        bytes.extend_from_slice(&self.num_indices.to_le_bytes());
        bytes.extend_from_slice(&(-1_i32).to_le_bytes());
        bytes.extend_from_slice(&(-1_i32).to_le_bytes());
        bytes.extend_from_slice(&0_i32.to_le_bytes());
        bytes
    }
}

/// 1:1 from disk
#[derive(Debug, Clone)]
#[repr(C)]
pub struct VertexBuffer {
    pub attributes: u8,
    pub num_uv_channels: u8,
    pub stride: u16,
    pub num_vertices: u32,
    /// Always -1
    pub ptr_render_data: i32,
    /// Always 0
    pub unk_0c: i32,
}

impl VertexBuffer {
    pub const SIZE: usize = 0x10;

    pub const fn has_bones(&self) -> bool {
        self.attributes & V_ATTR_FLAG_BONES != 0
    }

    pub const fn has_normals(&self) -> bool {
        self.attributes & V_ATTR_FLAG_NORMAL != 0
    }

    /// maybe morph
    pub const fn has_unk_attr(&self) -> bool {
        self.attributes & V_ATTR_FLAG_UNK != 0
    }

    pub const fn off_normal(&self) -> usize {
        if self.has_bones() { 12 + 8 } else { 12 }
    }

    pub const fn off_uv(&self) -> usize {
        let mut off = 12;
        if self.has_bones() {
            off += 8
        };
        if self.has_normals() {
            off += 4
        };
        if self.has_unk_attr() {
            off += 8
        };
        off
    }

    pub const fn attr_len(&self) -> usize {
        vertex_attr_len(self.attributes)
    }

    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<Self>(buf)?;

        let attributes = buf[0];
        if attributes > 5 {
            return Err(VolitionError::UnexpectedValue {
                desc: "VertexBuffer::attr unknown type",
                got: attributes as i32,
            });
        }

        let num_uv_channels = buf[1];

        if num_uv_channels > MAX_UVS {
            return Err(VolitionError::UnexpectedValue {
                desc: "MeshHeader::num_uvs higher than expected",
                got: num_uv_channels as i32,
            });
        }

        let stride = read_u16_le(buf, 0x2);

        let uv_len = (num_uv_channels as usize) * 4;
        let expected_stride = 12 + vertex_attr_len(attributes) + uv_len;

        if stride as usize != expected_stride {
            return Err(VolitionError::ExpectedExactValue {
                field: "VertexBuffer::stride (calculated from format)",
                expected: expected_stride as i32,
                got: expected_stride as i32 - stride as i32,
            });
        }

        let ptr_render_data = read_i32_le(buf, 0x8);
        if ptr_render_data != -1 {
            return Err(VolitionError::ExpectedExactValue {
                field: "VertexBuffer::ptr_render_data",
                expected: -1,
                got: ptr_render_data,
            });
        }

        let unk_0c = read_i32_le(buf, 0xc);
        if unk_0c != 0 {
            return Err(VolitionError::ExpectedExactValue {
                field: "VertexBuffer::unk_0c",
                expected: 0,
                got: unk_0c,
            });
        }

        Ok(Self {
            attributes,
            num_uv_channels,
            stride,
            num_vertices: read_u32_le(buf, 0x4),
            ptr_render_data,
            unk_0c,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        bytes.push(self.attributes);
        bytes.push(self.num_uv_channels);
        bytes.extend_from_slice(&self.stride.to_le_bytes());
        bytes.extend_from_slice(&self.num_vertices.to_le_bytes());
        bytes.extend_from_slice(&(-1_i32).to_le_bytes());
        bytes.extend_from_slice(&0_i32.to_le_bytes());
        bytes
    }
}

const fn vertex_attr_len(attr: u8) -> usize {
    let mut attr_len = 0;
    if attr & V_ATTR_FLAG_BONES != 0 {
        attr_len += 8;
    }
    if attr & V_ATTR_FLAG_NORMAL != 0 {
        attr_len += 4;
    }
    if attr & V_ATTR_FLAG_UNK != 0 {
        attr_len += 8;
    }
    attr_len
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_lod_mesh_header_cycle_bytes() {
        let mut buf = vec![];

        buf.extend_from_slice(&3.0_f32.to_le_bytes()); // aabb
        buf.extend_from_slice(&4.0_f32.to_le_bytes());
        buf.extend_from_slice(&5.0_f32.to_le_bytes());
        buf.extend_from_slice(&7.0_f32.to_le_bytes());
        buf.extend_from_slice(&8.0_f32.to_le_bytes());
        buf.extend_from_slice(&9.0_f32.to_le_bytes());

        buf.extend_from_slice(&0_i32.to_le_bytes()); // flags
        buf.extend_from_slice(&4_i32.to_le_bytes()); // num_lods
        buf.extend_from_slice(&(-1_i32).to_le_bytes()); // ptr_geom
        buf.extend_from_slice(&(-1_i32).to_le_bytes()); // ptr_shadow

        let hed = LodMeshHeader::from_bytes(&buf).unwrap();
        assert_eq!(buf, hed.to_bytes());
    }

    #[test]
    fn test_mesh_header_cycle_bytes() {
        let mut buf = vec![];

        buf.extend_from_slice(&9_i16.to_le_bytes()); // unk_00
        buf.extend_from_slice(&9_u16.to_le_bytes()); // num_surfaces
        buf.extend_from_slice(&(-1_i32).to_le_bytes()); // ptr_04
        buf.extend_from_slice(&(-1_i32).to_le_bytes()); // ptr_08
        buf.extend_from_slice(&0_i32.to_le_bytes()); // unk_0c

        let hed = MeshHeader::from_bytes(&buf).unwrap();
        assert_eq!(buf, hed.to_bytes());
    }

    #[test]
    fn test_surface_cycle_bytes() {
        let mut buf = vec![];

        buf.extend_from_slice(&3_u32.to_le_bytes()); // vbuf
        buf.extend_from_slice(&4_u32.to_le_bytes()); // start_index
        buf.extend_from_slice(&100_i32.to_le_bytes()); // start_vertex
        buf.extend_from_slice(&52_u16.to_le_bytes()); // num_indices
        buf.extend_from_slice(&7_i16.to_le_bytes()); // material

        let hed = Surface::from_bytes(&buf).unwrap();
        assert_eq!(buf, hed.to_bytes());
    }

    #[test]
    fn test_index_buffer_cycle_bytes() {
        let mut buf = vec![];

        buf.extend_from_slice(&4_i16.to_le_bytes()); // mesh_type
        buf.extend_from_slice(&100_u16.to_le_bytes()); // num_vertex_buffers
        buf.extend_from_slice(&52_u32.to_le_bytes()); // num_indices
        buf.extend_from_slice(&(-1_i32).to_le_bytes()); // runtime_08
        buf.extend_from_slice(&(-1_i32).to_le_bytes()); // runtime_0c
        buf.extend_from_slice(&0_i32.to_le_bytes()); // runtime_10

        let hed = IndexBuffer::from_bytes(&buf).unwrap();
        assert_eq!(buf, hed.to_bytes());
    }

    #[test]
    fn test_vertex_buffer_cycle_bytes() {
        let mut buf = vec![];

        buf.push(0); // attributes
        buf.push(3); // num_uv_channels
        buf.extend_from_slice(&24_u16.to_le_bytes()); // stride
        buf.extend_from_slice(&57_u32.to_le_bytes()); // num_vertices
        buf.extend_from_slice(&(-1_i32).to_le_bytes()); // ptr_render_data
        buf.extend_from_slice(&0_i32.to_le_bytes()); // unk_0c

        let hed = VertexBuffer::from_bytes(&buf).unwrap();
        assert_eq!(buf, hed.to_bytes());
    }
}
