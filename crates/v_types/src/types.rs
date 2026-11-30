// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

mod aabb;
mod material;
mod mesh;
mod packfile;
mod quaternion;
mod static_mesh;
mod vector;

pub use aabb::AABB;
pub use material::Material;
pub use material::MaterialDeserialized;
pub use material::MaterialTextureEntry;
pub use material::MaterialUnknown3;
pub use material::MaterialsDeserialized;
pub use material::MaterialsHeader;
pub use mesh::IndexBuffer;
pub use mesh::LodMeshData;
pub use mesh::LodMeshExtData;
pub use mesh::LodMeshHeader;
pub use mesh::LodMeshHeaderExt;
pub use mesh::Mesh;
pub use mesh::MeshHeader;
pub use mesh::Surface;
pub use mesh::VertexBuffer;
pub use packfile::Packfile;
pub use packfile::PackfileEntry;
pub use quaternion::Quaternion;
pub use static_mesh::StaticMesh;
pub use static_mesh::StaticMeshHeader;
pub use static_mesh::StaticMeshNavpoint;
pub use vector::Vector;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileType {
    Chunk,
    Packfile,
    StaticMesh,
}

impl FileType {
    pub fn signature(&self) -> i32 {
        match self {
            FileType::Chunk => ChunkHeader::SIGNATURE,
            FileType::Packfile => Packfile::SIGNATURE,
            FileType::StaticMesh => StaticMeshHeader::SIGNATURE,
        }
    }

    pub fn version(&self) -> u32 {
        match self {
            FileType::Chunk => ChunkHeader::VERSION,
            FileType::Packfile => Packfile::VERSION as u32,
            FileType::StaticMesh => StaticMeshHeader::VERSION as u32,
        }
    }
}
