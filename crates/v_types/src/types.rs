// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

mod aabb;
mod chunk;
mod light;
mod light_cull_tree;
mod material;
mod mesh;
mod packfile;
mod quaternion;
mod shader;
mod static_mesh;
mod vector;

pub use aabb::*;
pub use chunk::*;
pub use light::*;
pub use light_cull_tree::*;
pub use material::*;
pub use mesh::*;
pub use packfile::*;
pub use quaternion::*;
pub use shader::*;
pub use static_mesh::*;
pub use vector::*;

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
            FileType::Packfile => Packfile::VERSION,
            FileType::StaticMesh => StaticMeshHeader::VERSION as u32,
        }
    }
}
