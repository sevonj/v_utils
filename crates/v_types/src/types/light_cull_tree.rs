// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use crate::AABB;
use crate::Light;
use crate::Vector;
use crate::VolitionError;
use crate::util::*;

const CULL_MAX_LEAF_LIGHTS: usize = 4;

/// BVH tree for culling lights
#[derive(Default, Debug, Clone)]
pub struct LightCullTree {
    pub nodes: Vec<LightCullNode>,
    pub indices: Vec<u16>,
}

impl LightCullTree {
    /// Returns (LightCullTree, end_offset).
    pub fn from_bytes(buf: &[u8], start_offset: usize) -> Result<(Self, usize), VolitionError> {
        let mut offset = start_offset;

        let num_regions = read_u32_le(buf, offset);
        offset += 4;

        offset += 4; // unused / pad

        let num_indices = read_u32_le(buf, offset);
        offset += 4;

        offset += 4; // unused / pad

        let mut nodes = Vec::with_capacity(num_regions as usize);
        for _ in 0..num_regions {
            let data = try_read_bytes::<48>(buf, offset)?;
            offset += 48;
            nodes.push(LightCullNode {
                bounds_min: Vector::from_bytes(&data)?,
                num_lights: read_u32_le(&data, 0xc),
                bounds_max: Vector::from_bytes(&data[0x10..])?,
                idx_first: read_u32_le(&data, 0x1c),
                unused_0x20: read_i32_le(&data, 0x20),
                unused_0x24: read_i32_le(&data, 0x24),
                child_a: read_u32_le(&data, 0x28),
                child_b: read_u32_le(&data, 0x2c),
            });
        }

        let mut indices = Vec::with_capacity(num_indices as usize);
        for _ in 0..num_indices {
            indices.push(read_u16_le(buf, offset));
            offset += 2;
        }

        Ok((Self { nodes, indices }, offset))
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();

        out.extend_from_slice(&(self.nodes.len() as u32).to_le_bytes());
        out.extend_from_slice(&0_u32.to_le_bytes());
        out.extend_from_slice(&(self.indices.len() as u32).to_le_bytes());
        out.extend_from_slice(&0_u32.to_le_bytes());

        for region in &self.nodes {
            out.extend_from_slice(&region.bounds_min.to_bytes());
            out.extend_from_slice(&region.num_lights.to_le_bytes());
            out.extend_from_slice(&region.bounds_max.to_bytes());
            out.extend_from_slice(&region.idx_first.to_le_bytes());
            out.extend_from_slice(&region.unused_0x20.to_le_bytes());
            out.extend_from_slice(&region.unused_0x24.to_le_bytes());
            out.extend_from_slice(&region.child_a.to_le_bytes());
            out.extend_from_slice(&region.child_b.to_le_bytes());
        }

        for value in &self.indices {
            out.extend_from_slice(&value.to_le_bytes());
        }

        out
    }

    /// Generate a new tree from lights.
    // Not accurate to whatever Volition did, but seems to work good enough.
    pub fn generate(lights: &[Light]) -> Self {
        // Parented lights are culled along their parent, probably.
        let included: Vec<u16> = (0..lights.len())
            .filter(|&i| lights[i].parent_object_idx == -1)
            .map(|i| u16::try_from(i).unwrap())
            .collect();

        if included.is_empty() {
            return Self::default();
        }

        let mut nodes = Vec::new();
        let root = build_temp_node_recursive(&mut nodes, lights, &included);

        let mut order = Vec::with_capacity(nodes.len());
        let mut remap = vec![usize::MAX; nodes.len()];

        let mut queue = std::collections::VecDeque::new();
        queue.push_back(root);

        while let Some(old) = queue.pop_front() {
            remap[old] = order.len();
            order.push(old);

            if let Some((child_a, child_b)) = nodes[old].children {
                queue.push_back(child_a);
                queue.push_back(child_b);
            }
        }

        let mut cull_tree = Self {
            nodes: Vec::with_capacity(order.len()),
            indices: Vec::with_capacity(included.len()),
        };

        for old in order {
            let node = &nodes[old];

            let (num_lights, idx_first, child_a, child_b) = match node.children {
                Some((child_a, child_b)) => (0, 0, remap[child_a] as u32, remap[child_b] as u32),
                None => (
                    node.lights.len() as u32,
                    cull_tree.indices.len() as u32,
                    0,
                    0,
                ),
            };

            if node.children.is_none() {
                cull_tree.indices.extend_from_slice(&node.lights);
            }

            cull_tree.nodes.push(LightCullNode {
                bounds_min: node.bounds.min,
                num_lights,
                bounds_max: node.bounds.max,
                idx_first,
                unused_0x20: 0,
                unused_0x24: 0,
                child_a,
                child_b,
            });
        }

        cull_tree
    }
}

/// 1:1 from disk
#[repr(C)]
#[derive(Debug, Clone)]
pub struct LightCullNode {
    pub bounds_min: Vector,
    pub num_lights: u32,
    pub bounds_max: Vector,
    pub idx_first: u32,
    pub unused_0x20: i32,
    pub unused_0x24: i32,
    pub child_a: u32,
    pub child_b: u32,
}

// --- Private

#[derive(Debug, Clone)]
struct TempNode {
    bounds: AABB,
    lights: Vec<u16>,
    children: Option<(usize, usize)>,
}

fn lights_bounds(lights: &[Light], indices: &[u16]) -> AABB {
    let mut bounds = AABB {
        min: Vector::MAX,
        max: Vector::MIN,
    };
    for &i in indices {
        let light = &lights[usize::from(i)];
        bounds = bounds.union(&light.calc_bounds());
    }
    bounds
}

/// Build node and its children, appending to `nodes`.
/// Return: Node index
fn build_temp_node_recursive(
    nodes: &mut Vec<TempNode>,
    lights: &[Light],
    indices: &[u16],
) -> usize {
    let bounds = lights_bounds(lights, indices);

    let children = if indices.len() > CULL_MAX_LEAF_LIGHTS {
        let size = bounds.size();
        let axis = if size.x >= size.y && size.x >= size.z {
            0
        } else if size.y >= size.z {
            1
        } else {
            2
        };
        let plane = match axis {
            0 => (bounds.min.x + bounds.max.x) * 0.5,
            1 => (bounds.min.y + bounds.max.y) * 0.5,
            _ => (bounds.min.z + bounds.max.z) * 0.5,
        };
        let coord = |i: u16| match axis {
            0 => lights[usize::from(i)].position.x,
            1 => lights[usize::from(i)].position.y,
            _ => lights[usize::from(i)].position.z,
        };
        let mut hi = Vec::new();
        let mut lo = Vec::new();
        for &i in indices {
            if coord(i) < plane {
                lo.push(i);
            } else {
                hi.push(i);
            }
        }
        if hi.is_empty() || lo.is_empty() {
            None
        } else {
            let child_a =
                crate::types::light_cull_tree::build_temp_node_recursive(nodes, lights, &hi);
            let child_b =
                crate::types::light_cull_tree::build_temp_node_recursive(nodes, lights, &lo);
            Some((child_a, child_b))
        }
    } else {
        None
    };

    nodes.push(TempNode {
        bounds,
        lights: indices.to_vec(),
        children,
    });
    nodes.len() - 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Light;

    fn test_light(x: f32, y: f32, z: f32, radius: f32, parent: i32) -> Light {
        Light {
            position: Vector { x, y, z },
            outer_radius: radius,
            parent_object_idx: parent,
            ..Default::default()
        }
    }

    #[test]
    fn test_cull_tree_generate_empty() {
        let tree = LightCullTree::generate(&[]);
        assert!(tree.nodes.is_empty());
        assert!(tree.indices.is_empty());
    }

    #[test]
    fn test_cull_tree_generate_smol() {
        let lights = vec![test_light(1.0, 2.0, 3.0, 4.0, -1)];
        let tree = LightCullTree::generate(&lights);
        assert_eq!(tree.nodes.len(), 1);
        assert_eq!(tree.nodes[0].num_lights, 1);
        assert_eq!(tree.indices, vec![0]);
    }
}
