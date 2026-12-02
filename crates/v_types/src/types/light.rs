// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use crate::Vector;
use crate::VolitionError;
use crate::util::*;
use serde::{Deserialize, Serialize};

/// Structured for editability
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LightAssembled {
    pub name: String,
    pub flags: i32,
    pub color: Vector,
    pub unk_0x14: f32,
    pub unk_0x18: u32,
    pub unk_0x1c: u32,
    /// Animated brightness keyframes. Make your lights flicker! Appears to be clamped to 0.0..=1.0
    pub anim_frame_values: Vec<f32>,
    pub unkshorts: Vec<u16>,
    /// Sometimes count is negative, treated as absolute value. Wtf is this bullshit?
    pub num_unkshorts_neg: bool,
    pub unk_0x30: f32,
    pub unk_0x34: f32,
    pub unk_0x38: f32,
    pub origin: Vector,
    /// Swapping axes rotates light cone 90deg, but scaling seems to do nothing.
    pub rotation: [f32; 9],
    pub unk_0x6c: f32,
    pub unk_0x70: f32,
    pub radius_inner: f32,
    pub radius_outer: f32,
    pub render_dist: f32,
    pub parent_object_idx: i32,
    pub unk_0x88: f32,
    pub unk_0x8c: i32,
    pub unk_0x90: i32,
}

impl LightAssembled {
    pub fn new(
        light: &Light,
        name: String,
        anim_frame_values: Vec<f32>,
        unkshorts: Vec<u16>,
    ) -> Self {
        Self {
            name,
            flags: light.flags,
            color: light.color,
            unk_0x14: light.unk_0x14,
            unk_0x18: light.unk_0x18,
            unk_0x1c: light.unk_0x1c,
            anim_frame_values,
            unkshorts,
            num_unkshorts_neg: light.num_light_unkshorts < 0,
            unk_0x30: light.unk_0x30,
            unk_0x34: light.unk_0x34,
            unk_0x38: light.unk_0x38,
            origin: light.origin,
            rotation: light.rotation,
            unk_0x6c: light.unk_0x6c,
            unk_0x70: light.unk_0x70,
            radius_inner: light.radius_inner,
            radius_outer: light.radius_outer,
            render_dist: light.render_dist,
            parent_object_idx: light.parent_object_idx,
            unk_0x88: light.unk_0x88,
            unk_0x8c: light.unk_0x8c,
            unk_0x90: light.unk_0x90,
        }
    }

    pub fn to_light(&self) -> Light {
        Light {
            flags: self.flags,
            unk_0x04: 0,
            color: self.color,
            unk_0x14: self.unk_0x14,
            unk_0x18: self.unk_0x18,
            unk_0x1c: self.unk_0x1c,
            num_anim_frames: self.anim_frame_values.len() as u32,
            ptr_0x24: -1,
            num_light_unkshorts: if self.num_unkshorts_neg {
                -(self.unkshorts.len() as i32)
            } else {
                self.unkshorts.len() as i32
            },
            ptr_0x2c: -1,
            unk_0x30: self.unk_0x30,
            unk_0x34: self.unk_0x34,
            unk_0x38: self.unk_0x38,
            origin: self.origin,
            rotation: self.rotation,
            unk_0x6c: self.unk_0x6c,
            unk_0x70: self.unk_0x70,
            radius_inner: self.radius_inner,
            radius_outer: self.radius_outer,
            render_dist: self.render_dist,
            ptr_0x80: -1,
            parent_object_idx: self.parent_object_idx,
            unk_0x88: self.unk_0x88,
            unk_0x8c: self.unk_0x8c,
            unk_0x90: self.unk_0x90,
        }
    }
}

/// 1:1 from disk
#[derive(Debug, Clone)]
pub struct Light {
    pub flags: i32,
    /// Always 0
    pub unk_0x04: i32,
    pub color: Vector,
    pub unk_0x14: f32,
    pub unk_0x18: u32,
    pub unk_0x1c: u32,
    /// Animated brightness
    pub num_anim_frames: u32,
    /// Always -1
    pub ptr_0x24: i32,
    /// Sometimes count is negative, treated as absolute value. Wtf is this bullshit?
    pub num_light_unkshorts: i32,
    /// Always -1
    pub ptr_0x2c: i32,
    pub unk_0x30: f32,
    pub unk_0x34: f32,
    pub unk_0x38: f32,
    pub origin: Vector,
    pub rotation: [f32; 9],
    pub unk_0x6c: f32,
    pub unk_0x70: f32,
    pub radius_inner: f32,
    pub radius_outer: f32,
    pub render_dist: f32,
    /// Always -1
    pub ptr_0x80: i32,
    pub parent_object_idx: i32,
    pub unk_0x88: f32,
    pub unk_0x8c: i32,
    pub unk_0x90: i32,
}

impl Light {
    pub fn from_le_unsized(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<Self>(buf)?;
        Self::from_le_bytes(buf[..size_of::<Self>()].try_into().unwrap())
    }

    pub fn from_le_bytes(buf: &[u8; size_of::<Self>()]) -> Result<Self, VolitionError> {
        let unk_0x04 = read_i32_le(buf, 0x04);
        if unk_0x04 != 0 {
            return Err(VolitionError::ExpectedExactValue {
                field: "Light::unk_0x04",
                expected: 0,
                got: unk_0x04,
            });
        }
        let ptr_0x24 = read_i32_le(buf, 0x24);
        if ptr_0x24 != -1 {
            return Err(VolitionError::ExpectedExactValue {
                field: "Light::ptr_0x24",
                expected: -1,
                got: ptr_0x24,
            });
        }
        let ptr_0x2c = read_i32_le(buf, 0x2c);
        if ptr_0x2c != -1 {
            return Err(VolitionError::ExpectedExactValue {
                field: "Light::ptr_0x2c",
                expected: -1,
                got: ptr_0x2c,
            });
        }
        let ptr_0x80 = read_i32_le(buf, 0x80);
        if ptr_0x80 != -1 {
            return Err(VolitionError::ExpectedExactValue {
                field: "Light::ptr_0x80",
                expected: -1,
                got: ptr_0x80,
            });
        }

        Ok(Self {
            flags: read_i32_le(buf, 0x00),
            unk_0x04,
            color: Vector::from_le_unsized(&buf[0x08..])?,
            unk_0x14: read_f32_le(buf, 0x14),
            unk_0x18: read_u32_le(buf, 0x18),
            unk_0x1c: read_u32_le(buf, 0x1c),
            num_anim_frames: read_u32_le(buf, 0x20),
            ptr_0x24,
            num_light_unkshorts: read_i32_le(buf, 0x28),
            ptr_0x2c,
            unk_0x30: read_f32_le(buf, 0x30),
            unk_0x34: read_f32_le(buf, 0x34),
            unk_0x38: read_f32_le(buf, 0x38),
            origin: Vector::from_le_unsized(&buf[0x3c..])?,
            rotation: [
                read_f32_le(buf, 0x48),
                read_f32_le(buf, 0x4c),
                read_f32_le(buf, 0x50),
                read_f32_le(buf, 0x54),
                read_f32_le(buf, 0x58),
                read_f32_le(buf, 0x5c),
                read_f32_le(buf, 0x60),
                read_f32_le(buf, 0x64),
                read_f32_le(buf, 0x68),
            ],
            unk_0x6c: read_f32_le(buf, 0x6c),
            unk_0x70: read_f32_le(buf, 0x70),
            radius_inner: read_f32_le(buf, 0x74),
            radius_outer: read_f32_le(buf, 0x78),
            render_dist: read_f32_le(buf, 0x7c),
            ptr_0x80,
            parent_object_idx: read_i32_le(buf, 0x84),
            unk_0x88: read_f32_le(buf, 0x88),
            unk_0x8c: read_i32_le(buf, 0x8c),
            unk_0x90: read_i32_le(buf, 0x90),
        })
    }

    pub fn to_le_bytes(&self) -> [u8; size_of::<Self>()] {
        let mut bytes = [0; size_of::<Self>()];
        bytes[0x00..0x04].copy_from_slice(&self.flags.to_le_bytes());
        bytes[0x04..0x08].copy_from_slice(&self.unk_0x04.to_le_bytes());
        bytes[0x08..0x14].copy_from_slice(&self.color.to_le_bytes());
        bytes[0x14..0x18].copy_from_slice(&self.unk_0x14.to_le_bytes());
        bytes[0x18..0x1c].copy_from_slice(&self.unk_0x18.to_le_bytes());
        bytes[0x1c..0x20].copy_from_slice(&self.unk_0x1c.to_le_bytes());
        bytes[0x20..0x24].copy_from_slice(&self.num_anim_frames.to_le_bytes());
        bytes[0x24..0x28].copy_from_slice(&self.ptr_0x24.to_le_bytes());
        bytes[0x28..0x2c].copy_from_slice(&self.num_light_unkshorts.to_le_bytes());
        bytes[0x2c..0x30].copy_from_slice(&self.ptr_0x2c.to_le_bytes());
        bytes[0x30..0x34].copy_from_slice(&self.unk_0x30.to_le_bytes());
        bytes[0x34..0x38].copy_from_slice(&self.unk_0x34.to_le_bytes());
        bytes[0x38..0x3c].copy_from_slice(&self.unk_0x38.to_le_bytes());
        bytes[0x3c..0x48].copy_from_slice(&self.origin.to_le_bytes());
        bytes[0x48..0x4c].copy_from_slice(&self.rotation[0].to_le_bytes());
        bytes[0x4c..0x50].copy_from_slice(&self.rotation[1].to_le_bytes());
        bytes[0x50..0x54].copy_from_slice(&self.rotation[2].to_le_bytes());
        bytes[0x54..0x58].copy_from_slice(&self.rotation[3].to_le_bytes());
        bytes[0x58..0x5c].copy_from_slice(&self.rotation[4].to_le_bytes());
        bytes[0x5c..0x60].copy_from_slice(&self.rotation[5].to_le_bytes());
        bytes[0x60..0x64].copy_from_slice(&self.rotation[6].to_le_bytes());
        bytes[0x64..0x68].copy_from_slice(&self.rotation[7].to_le_bytes());
        bytes[0x68..0x6c].copy_from_slice(&self.rotation[8].to_le_bytes());
        bytes[0x6c..0x70].copy_from_slice(&self.unk_0x6c.to_le_bytes());
        bytes[0x70..0x74].copy_from_slice(&self.unk_0x70.to_le_bytes());
        bytes[0x74..0x78].copy_from_slice(&self.radius_inner.to_le_bytes());
        bytes[0x78..0x7c].copy_from_slice(&self.radius_outer.to_le_bytes());
        bytes[0x7c..0x80].copy_from_slice(&self.render_dist.to_le_bytes());
        bytes[0x80..0x84].copy_from_slice(&self.ptr_0x80.to_le_bytes());
        bytes[0x84..0x88].copy_from_slice(&self.parent_object_idx.to_le_bytes());
        bytes[0x88..0x8c].copy_from_slice(&self.unk_0x88.to_le_bytes());
        bytes[0x8c..0x90].copy_from_slice(&self.unk_0x8c.to_le_bytes());
        bytes[0x90..0x94].copy_from_slice(&self.unk_0x90.to_le_bytes());

        bytes
    }
}
