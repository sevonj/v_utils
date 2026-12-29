// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use crate::FileType;
use crate::LodMeshData;
use crate::LodMeshExtData;
use crate::LodMeshHeader;
use crate::LodMeshHeaderExt;
use crate::MaterialsRearranged;
use crate::Quaternion;
use crate::Surface;
use crate::Vector;
use crate::VertexBuffer;
use crate::VolitionError;
use crate::util::*;

pub const MAX_TEXTURES: u16 = 100;
pub const MAX_NAVPOINTS: u16 = 100;
pub const MAX_BONES: u32 = 500;

/// Rearranged for editability.
/// "cmesh and smesh share the same structure, called static_mesh (not confusing)"
#[derive(Debug, Clone)]
pub struct StaticMesh {
    pub header: StaticMeshHeader,
    pub texture_addr_maybe: Vec<i32>,
    pub texture_names: Vec<String>,
    pub navpoints: Vec<StaticMeshNavpoint>,
    /// Maybe.
    pub bone_indices: Vec<i32>,
    pub matlib: MaterialsRearranged,
    pub lod_header: LodMeshHeader,
    pub lod_mesh_header_ext: Option<LodMeshHeaderExt>,
    pub ext_data: Option<LodMeshExtData>,
    pub lod_meshes: Vec<LodMeshData>,
}

impl StaticMesh {
    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        let header = StaticMeshHeader::from_bytes(buf)?;
        let mut offset = 0x40usize; // header is 0x30 bytes, padded to 0x40

        let num_textures = header.num_textures as usize;
        let num_navpoints = header.num_navpoints as usize;
        let num_bones = header.num_bones as usize;

        let mut texture_flags = Vec::with_capacity(num_textures);
        for _ in 0..num_textures {
            texture_flags.push(read_i32_le(buf, offset));
            offset += 4;
        }

        offset = aligned(offset, 16);
        offset += 1; // for some there's an extra null byte at start
        let mut texture_names = Vec::with_capacity(num_textures);
        for _ in 0..num_textures {
            let name = read_cstr(buf, offset)?;
            offset += name.len() + 1;
            texture_names.push(name.to_string());
        }

        let mut navpoints = Vec::with_capacity(num_navpoints);
        if num_navpoints > 0 {
            offset = aligned(offset, 16);
            for _ in 0..num_navpoints {
                navpoints.push(StaticMeshNavpoint::from_bytes(&buf[offset..])?);
                offset += StaticMeshNavpoint::SIZE;
            }
        }

        let mut bone_indices = Vec::with_capacity(num_bones);
        if num_bones > 0 {
            offset = aligned(offset, 16);
            for _ in 0..num_bones {
                bone_indices.push(read_i32_le(buf, offset));
                offset += 4;
            }
        }

        offset = aligned(offset, 4);
        let (matlib, matlib_end) = MaterialsRearranged::from_bytes(buf, offset)?;
        offset = matlib_end;

        let lod_header = LodMeshHeader::from_bytes(&buf[offset..])?;
        offset += LodMeshHeader::SIZE;

        let lod_mesh_header_ext = if header.lod_ext_format != 0 {
            let ext = LodMeshHeaderExt::from_bytes(&buf[offset..])?;
            offset += LodMeshHeaderExt::SIZE;
            Some(ext)
        } else {
            None
        };

        let num_lods = lod_header.num_lods as usize;

        let (mesh_headers, shadow_headers, headers_end) = lod_header.read_headers(buf, offset)?;
        offset = headers_end;

        let mut mesh_surfaces = Vec::with_capacity(num_lods);
        let mut shadow_surfaces = if lod_header.has_shadow_meshes() {
            Some(Vec::with_capacity(num_lods))
        } else {
            None
        };

        for i in 0..num_lods {
            mesh_surfaces.push(mesh_headers[i].read_surfaces(buf, &mut offset)?);

            if let Some(headers) = &shadow_headers {
                let surfaces = headers[i].read_surfaces(buf, &mut offset)?;
                for surf in &surfaces {
                    if surf.vbuf != 0 {
                        return Err(VolitionError::ExpectedExactValue {
                            field: "Surface::vbuf (shadow mesh)",
                            expected: 0,
                            got: surf.vbuf as i32,
                        });
                    }
                }
                shadow_surfaces.as_mut().unwrap().push(surfaces);
            }
        }

        let (lod_meshes, buffers_end) = lod_header.read_buffers(
            buf,
            offset,
            mesh_headers,
            mesh_surfaces,
            shadow_headers,
            shadow_surfaces,
        )?;
        offset = buffers_end;

        let ext_data = match &lod_mesh_header_ext {
            Some(ext) => {
                let (data, _) = ext.read_data(lod_header.num_lods as usize, buf, offset)?;
                Some(data)
            }
            None => None,
        };

        Ok(Self {
            header,
            texture_addr_maybe: texture_flags,
            texture_names,
            navpoints,
            bone_indices,
            matlib,
            lod_header,
            lod_mesh_header_ext,
            ext_data,
            lod_meshes,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();

        align_pad!(out, 0, 16);

        out.extend_from_slice(&self.header.to_bytes());
        out.extend(std::iter::repeat_n(0, 0x40 - StaticMeshHeader::SIZE));

        for flag in &self.texture_addr_maybe {
            out.extend_from_slice(&flag.to_le_bytes());
        }

        align_pad!(out, 0, 16);
        out.push(0);
        for name in &self.texture_names {
            out.extend_from_slice(name.as_bytes());
            out.push(0);
        }

        if !self.navpoints.is_empty() {
            align_pad!(out, 0, 16);
            for navpoint in &self.navpoints {
                out.extend_from_slice(&navpoint.to_bytes());
            }
        }

        if !self.bone_indices.is_empty() {
            align_pad!(out, 0, 16);
            for boneidx in &self.bone_indices {
                out.extend_from_slice(&boneidx.to_le_bytes());
            }
        }

        let matlib_bytes = self.matlib.to_bytes(out.len());
        out.extend_from_slice(&matlib_bytes);

        out.extend_from_slice(&self.lod_header.to_bytes());
        if let Some(ext) = &self.lod_mesh_header_ext {
            out.extend_from_slice(&ext.to_bytes());
        }

        align_pad!(out, 0, 16);
        for lod in &self.lod_meshes {
            out.extend_from_slice(&lod.mesh.header.to_bytes());
        }
        for lod in &self.lod_meshes {
            if let Some(shadow_mesh) = &lod.shadow_mesh {
                out.extend_from_slice(&shadow_mesh.header.to_bytes());
            }
        }
        for lod in &self.lod_meshes {
            let mesh = &lod.mesh;
            for surface in &mesh.surfaces {
                out.extend_from_slice(&surface.to_bytes());
            }

            if let Some(shadow_mesh) = &lod.shadow_mesh {
                for surface in &shadow_mesh.surfaces {
                    out.extend_from_slice(&surface.to_bytes());
                }
            }
        }
        for lod in &self.lod_meshes {
            let mesh = &lod.mesh;
            align_pad!(out, 0, 4);
            out.extend_from_slice(&mesh.index_header.to_bytes());

            for vertex_header in &mesh.vertex_headers {
                out.extend_from_slice(&vertex_header.to_bytes());
            }

            if let Some(shadow_mesh) = &lod.shadow_mesh {
                align_pad!(out, 0, 4);
                out.extend_from_slice(&shadow_mesh.index_header.to_bytes());

                for vertex_header in &shadow_mesh.vertex_headers {
                    out.extend_from_slice(&vertex_header.to_bytes());
                }
            }

            if lod.shadow_mesh.is_some() {
                align_pad!(out, 0, 16);
                out.extend_from_slice(&lod.shadow_vbuf);

                align_pad!(out, 0, 16);
                out.extend_from_slice(&lod.shadow_ibuf);
            }
        }

        if let Some(ext_data) = &self.ext_data {
            let ext_bytes = ext_data.to_bytes(out.len());
            out.extend_from_slice(&ext_bytes);
        }

        align_pad!(out, 0, 16);

        out
    }

    pub fn dump_wavefront(&self, g_smesh: Option<&[u8]>, separate_surfaces: bool) -> String {
        let mut out = String::new();

        out += "# v_modelview StaticMesh dump\n";
        if self.lod_header.has_shadow_meshes() {
            out += "# INFO: Model has shadow mesh.\n";
        } else {
            out += "# INFO: Model doesn't have shadow mesh.\n";
        }
        if separate_surfaces {
            out += "# INFO: separate_surfaces enabled. Every surface is a separate object.\n";
        }
        if g_smesh.is_none() {
            out += "# WARNING: GPU file not loaded. Dumping only shadow meshes.\n";
        }

        fn write_vertices(out: &mut String, vhead: &VertexBuffer, vbuf: &[u8]) {
            let stride = vhead.stride as usize;
            for i in 0..vhead.num_vertices as usize {
                let v_off = i * stride;
                let pos = Vector::from_bytes(&vbuf[v_off..]).unwrap();
                let (u, v) = if vhead.num_uv_channels > 0 {
                    let uv_offset = v_off + vhead.off_uv();
                    (
                        read_i16_le(vbuf, uv_offset) as f32 / 1024.0,
                        read_i16_le(vbuf, uv_offset + 2) as f32 / 1024.0,
                    )
                } else {
                    (0.0, 0.0)
                };
                let normal_offset = v_off + vhead.off_normal();
                let (nx, ny, nz) = if vhead.has_normals() {
                    (
                        vbuf[normal_offset] as f32 / 128.0 - 0.5,
                        vbuf[normal_offset + 1] as f32 / 128.0 - 0.5,
                        vbuf[normal_offset + 2] as f32 / 128.0 - 0.5,
                    )
                } else {
                    (0.0, 0.0, 0.0)
                };
                *out += &format!("v {} {} {}\n", pos.x, pos.y, pos.z);
                *out += &format!("vt {u} {v}\n");
                *out += &format!("vn {nx} {ny} {nz}\n");
            }
        }

        fn write_indices(out: &mut String, base_index: usize, surf: &Surface, ibuf: &[u8]) {
            let start = surf.start_index as usize;
            let end = start + surf.num_indices as usize;

            for i in start..end - 2 {
                let a = base_index + read_u16_le(ibuf, i * 2) as usize;
                let b = base_index + read_u16_le(ibuf, i * 2 + 2) as usize;
                let c = base_index + read_u16_le(ibuf, i * 2 + 4) as usize;
                if (i - start).is_multiple_of(2) {
                    *out += &format!("f {a}/{a}/{a} {b}/{b}/{b} {c}/{c}/{c}\n");
                } else {
                    *out += &format!("f {a}/{a}/{a} {c}/{c}/{c} {b}/{b}/{b}\n");
                }
            }
        }

        let buffers = g_smesh.map(|g_smesh| self.render_buffers(g_smesh).unwrap());
        if let Some(buffers) = &buffers {
            assert_eq!(buffers.len(), self.lod_meshes.len());
        }

        let mut base_index = 1;
        for (lod, mesh) in self.lod_meshes.iter().enumerate() {
            if let Some(buffers) = &buffers {
                let (vbufs, ibuf) = &buffers[lod];
                let mesh = &mesh.mesh;

                if !separate_surfaces {
                    out += &format!("o lod_{lod}\n");
                }

                for (i, surf) in mesh.surfaces.iter().enumerate() {
                    if separate_surfaces {
                        out += &format!("o lod_{lod}_surf{i}\n");
                    }
                    let mat_name = self.matlib.materials[surf.material as usize].id;
                    out += &format!("usemtl mat_{mat_name:08X}\n");

                    let vhead = &mesh.vertex_headers[surf.vbuf as usize];
                    let vbuf = vbufs[surf.vbuf as usize];
                    write_vertices(&mut out, vhead, vbuf);
                    write_indices(&mut out, base_index, surf, ibuf);
                    base_index += vhead.num_vertices as usize;
                }
            }

            if let Some(shadow_mesh) = &mesh.shadow_mesh {
                if !separate_surfaces {
                    out += &format!("o lod_{lod}_shadow\n");
                }

                let vbuf = &mesh.shadow_vbuf;
                let ibuf = &mesh.shadow_ibuf;
                for (i, surf) in shadow_mesh.surfaces.iter().enumerate() {
                    if separate_surfaces {
                        out += &format!("o lod_{lod}_shadow_surf{i}\n");
                    }
                    let mat_name = self.matlib.materials[surf.material as usize].id;
                    out += &format!("usemtl mat_{mat_name:08X}\n");

                    let vhead = &shadow_mesh.vertex_headers[surf.vbuf as usize];
                    write_vertices(&mut out, vhead, vbuf);
                    write_indices(&mut out, base_index, surf, ibuf);
                    base_index += vhead.num_vertices as usize;
                }
            }
        }

        out
    }

    /// Return: vec<(vbufs, ibuf)>
    #[allow(clippy::type_complexity)]
    pub fn render_buffers<'a>(
        &self,
        buf: &'a [u8],
    ) -> Result<Vec<(Vec<&'a [u8]>, &'a [u8])>, VolitionError> {
        let mut offset = 0;
        let mut datas = vec![];
        for lod_mesh in &self.lod_meshes {
            offset = aligned(offset, 16);
            let mut vbufs = vec![];
            for vertex_head in &lod_mesh.mesh.vertex_headers {
                let len = vertex_head.num_vertices as usize * vertex_head.stride as usize;
                let end = offset + len;
                vbufs.push(&buf[offset..end]);
                offset += len;
            }

            offset = aligned(offset, 16);
            let len = lod_mesh.mesh.index_header.num_indices as usize * 2;
            let end = offset + len;
            datas.push((vbufs, &buf[offset..end]));
            offset += len;
        }
        Ok(datas)
    }
}

/// 1:1 from disk
#[derive(Debug, Clone)]
#[repr(C)]
pub struct StaticMeshHeader {
    pub magic: i32,
    pub version: i16,
    pub mesh_flags: i16,
    pub unk_08: i32,
    pub num_textures: u16,
    pub num_navpoints: u16,
    pub unk_10: i32,
    pub bounding_center: Vector,
    pub bounding_radius: f32,
    /// maybe?
    pub num_bones: u32,
    pub unk_28: i32,
    pub lod_ext_format: i32,
}

impl StaticMeshHeader {
    pub const SIGNATURE: i32 = 0x424BD00D;
    pub const VERSION: i16 = 33;
    pub const SIZE: usize = 0x30;

    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<Self>(buf)?;

        let magic = read_i32_le(buf, 0);
        if magic != Self::SIGNATURE {
            return Err(VolitionError::ExpectedExactValue {
                field: "StaticMesh::magic",
                expected: Self::SIGNATURE,
                got: magic,
            });
        }

        let version = read_i16_le(buf, 0x4);
        if version != Self::VERSION {
            return Err(VolitionError::UnknownVersion(
                FileType::Packfile,
                version as u32,
            ));
        }

        let num_textures = read_u16_le(buf, 0xc);
        if num_textures > MAX_TEXTURES {
            return Err(VolitionError::ValueTooHigh {
                field: "StaticMeshHeader::num_textures",
                max: MAX_TEXTURES as usize,
                got: num_textures as usize,
            });
        }

        let num_navpoints = read_u16_le(buf, 0xe);
        if num_navpoints > MAX_NAVPOINTS {
            return Err(VolitionError::ValueTooHigh {
                field: "StaticMeshHeader::num_navpoints",
                max: MAX_NAVPOINTS as usize,
                got: num_navpoints as usize,
            });
        }

        let num_bones = read_u32_le(buf, 0x24);
        if num_bones > MAX_BONES {
            return Err(VolitionError::ValueTooHigh {
                field: "StaticMeshHeader::num_bones",
                max: MAX_BONES as usize,
                got: num_bones as usize,
            });
        }

        let lod_ext_format = read_i32_le(buf, 0x2c);
        if ![0, 2].contains(&lod_ext_format) {
            return Err(VolitionError::UnexpectedValue {
                desc: "StaticMesh::lod_ext_format expected 0 or 2",
                got: lod_ext_format,
            });
        }

        Ok(Self {
            magic,
            version,
            mesh_flags: read_i16_le(buf, 0x6),
            unk_08: read_i32_le(buf, 0x8),
            num_textures,
            num_navpoints,
            unk_10: read_i32_le(buf, 0x10),
            bounding_center: Vector::from_bytes(&buf[0x14..])?,
            bounding_radius: read_f32_le(buf, 0x20),
            num_bones,
            unk_28: read_i32_le(buf, 0x28),
            lod_ext_format,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        bytes.extend_from_slice(&Self::SIGNATURE.to_le_bytes());
        bytes.extend_from_slice(&Self::VERSION.to_le_bytes());
        bytes.extend_from_slice(&self.mesh_flags.to_le_bytes());
        bytes.extend_from_slice(&self.unk_08.to_le_bytes());
        bytes.extend_from_slice(&self.num_textures.to_le_bytes());
        bytes.extend_from_slice(&self.num_navpoints.to_le_bytes());
        bytes.extend_from_slice(&self.unk_10.to_le_bytes());
        bytes.extend_from_slice(&self.bounding_center.to_bytes());
        bytes.extend_from_slice(&self.bounding_radius.to_le_bytes());
        bytes.extend_from_slice(&self.num_bones.to_le_bytes());
        bytes.extend_from_slice(&self.unk_28.to_le_bytes());
        bytes.extend_from_slice(&self.lod_ext_format.to_le_bytes());
        bytes
    }
}

/// 1:1 from disk
/// Navigation reference point
/// Used for IK?
#[derive(Debug, Clone)]
#[repr(C)]
pub struct StaticMeshNavpoint {
    /// name to reference nav point by
    pub name: [u8; 64],
    /// vid this navp is attached to.
    /// Always 0 on disk
    pub vid: i32,
    /// position of navpoint in object coords
    pub pos: Vector,
    /// quaternion representation of navpoint
    pub orient: Quaternion,
}

impl StaticMeshNavpoint {
    pub const SIZE: usize = 0x60;

    pub fn from_bytes(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<Self>(buf)?;

        let vid = read_i32_le(buf, 0x40);
        if vid != 0 {
            return Err(VolitionError::ExpectedExactValue {
                field: "StaticMeshNavpoint::vid",
                expected: 0,
                got: vid,
            });
        }

        Ok(Self {
            name: read_bytes(buf, 0x0),
            vid,
            pos: Vector::from_bytes(&buf[0x44..])?,
            orient: Quaternion::from_bytes(&buf[0x50..])?,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        bytes.extend_from_slice(&self.name);
        bytes.extend_from_slice(&self.vid.to_le_bytes());
        bytes.extend_from_slice(&self.pos.to_bytes());
        bytes.extend_from_slice(&self.orient.to_bytes());
        bytes
    }

    pub fn name(&self) -> Result<&str, VolitionError> {
        read_cstr(&self.name, 0)
    }
}

#[cfg(test)]
mod tests {

    use std::path::PathBuf;

    use super::*;

    const NUM_SMESH: usize = 659;
    const NUM_CMESH: usize = 3028;

    #[test]
    fn test_header_cycle_bytes() {
        let mut buf = vec![];

        buf.extend_from_slice(&StaticMeshHeader::SIGNATURE.to_le_bytes());
        buf.extend_from_slice(&StaticMeshHeader::VERSION.to_le_bytes());
        buf.extend_from_slice(&4_i16.to_le_bytes()); // mesh_flags
        buf.extend_from_slice(&5_i32.to_le_bytes()); // unk_08
        buf.extend_from_slice(&6_i16.to_le_bytes()); // num_textures
        buf.extend_from_slice(&7_i16.to_le_bytes()); // num_navpoints
        buf.extend_from_slice(&7_i32.to_le_bytes()); // unk_10
        buf.extend_from_slice(&3.0_f32.to_le_bytes()); // pos
        buf.extend_from_slice(&4.0_f32.to_le_bytes());
        buf.extend_from_slice(&5.0_f32.to_le_bytes());
        buf.extend_from_slice(&6.0_f32.to_le_bytes()); // radius
        buf.extend_from_slice(&7_u32.to_le_bytes()); // num_bones
        buf.extend_from_slice(&8_i32.to_le_bytes()); // unk_28
        buf.extend_from_slice(&2_i32.to_le_bytes()); // lod_ext_format

        let hed = StaticMeshHeader::from_bytes(&buf).unwrap();
        assert_eq!(buf, hed.to_bytes());
    }

    #[test]
    fn test_navpoint_cycle_bytes() {
        let mut buf = vec![];

        buf.extend_from_slice(&[67_u8; 64]);
        buf.extend_from_slice(&0_i32.to_le_bytes());
        buf.extend_from_slice(&3.0_f32.to_le_bytes());
        buf.extend_from_slice(&4.0_f32.to_le_bytes());
        buf.extend_from_slice(&5.0_f32.to_le_bytes());
        buf.extend_from_slice(&(-5.0_f32).to_le_bytes());
        buf.extend_from_slice(&(-5.0_f32).to_le_bytes());
        buf.extend_from_slice(&(-5.0_f32).to_le_bytes());
        buf.extend_from_slice(&(-5.0_f32).to_le_bytes());

        let hed = StaticMeshNavpoint::from_bytes(&buf).unwrap();
        assert_eq!(buf, hed.to_bytes());
    }

    #[cfg(not(feature = "no_gamedata"))]
    #[test]
    fn test_cycle_every_smesh_to_end() {
        let samples_path = PathBuf::from("../../samples/meshes_extracted");

        let mut num_failed = 0;
        let mut num_tested = 0;
        for entry in std::fs::read_dir(samples_path).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();

            if !entry.metadata().unwrap().is_file() || path.extension().unwrap() != "smesh_pc" {
                continue;
            }
            num_tested += 1;

            let input_buf = std::fs::read(&path).unwrap();
            let smesh = StaticMesh::from_bytes(&input_buf).unwrap();

            let out_buf = smesh.to_bytes();

            if out_buf != input_buf {
                num_failed += 1;
                println!("ERR: {path:?}");
                println!(
                    "exp len: {:X}, got len: {:X}",
                    input_buf.len(),
                    out_buf.len()
                );
            }
        }
        println!("num_tested: {num_tested}, num_failed: {num_failed} / {NUM_SMESH}");
        assert!(num_tested > 0);
        assert_eq!(num_failed, 0);
    }

    #[cfg(not(feature = "no_gamedata"))]
    #[test]
    fn test_cycle_every_cmesh_to_end() {
        let samples_path = PathBuf::from("../../samples/meshes_extracted");

        let mut num_failed = 0;
        let mut num_tested = 0;
        for entry in std::fs::read_dir(samples_path).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();

            if !entry.metadata().unwrap().is_file() || path.extension().unwrap() != "cmesh_pc" {
                continue;
            }
            num_tested += 1;

            let input_buf = std::fs::read(&path).unwrap();
            let smesh = StaticMesh::from_bytes(&input_buf).unwrap();

            let out_buf = smesh.to_bytes();

            if out_buf != input_buf {
                num_failed += 1;
                println!("ERR: {path:?}");
                println!(
                    "exp len: {:X}, got len: {:X}",
                    input_buf.len(),
                    out_buf.len()
                );
            }
        }
        println!("num_tested: {num_tested}, num_failed: {num_failed} / {NUM_CMESH}");
        assert!(num_tested > 0);
        assert_eq!(num_failed, 0);
    }
}
