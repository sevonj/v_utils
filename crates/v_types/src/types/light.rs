// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use crate::AABB;
use crate::Vector;
use crate::VolitionError;
use crate::util::*;
use serde::{Deserialize, Serialize};

/// 1:1 from disk
#[derive(Default, Debug, Clone)]
pub struct Light {
    pub flags: i32,
    pub unk_0x04: i32,
    pub color: Vector,
    pub unk_0x14: f32,
    pub unk_0x18: u32,
    pub unk_0x1c: u32,
    /// Animated brightness
    pub num_brightness_keyframes: u32,
    pub ptr_0x24: i32,
    /// Sometimes count is negative, treated as absolute value. Wtf is this bullshit?
    pub num_unkshorts: i32,
    pub ptr_0x2c: i32,
    pub unk_0x30: f32,
    pub unk_0x34: f32,
    pub unk_0x38: f32,
    pub position: Vector,
    pub rotation: [f32; 9],
    pub inner_cone_half_angle: f32,
    pub outer_cone_half_angle: f32,
    pub inner_radius: f32,
    pub outer_radius: f32,
    pub fade_distance: f32,
    pub ptr_0x80: i32,
    pub parent_object_idx: i32,
    pub unk_0x88: f32,
    pub unk_0x8c: i32,
    pub unk_0x90: i32,
}

impl Light {
    pub const FLAG_INVERT_DRAW_DIST: i32 = 0x8; // Light is only visible from far away
    pub const FLAG_FADE_ENABLED: i32 = 0x10;
    pub const FLAG_DISABLE_AT_DAYTIME: i32 = 0x20;
    pub const FLAG_0X40: i32 = 0x40;
    pub const FLAG_0X80: i32 = 0x80;
    pub const FLAG_LIGHT_WORLD: i32 = 0x100;
    pub const FLAG_LIGHT_CHARACTERS: i32 = 0x200;
    pub const FLAG_CAST_WORLD_SHADOWS: i32 = 0x400;
    pub const FLAG_CAST_CHARACTER_SHADOWS: i32 = 0x800;
    pub const FLAG_0X2000: i32 = 0x2000;
    pub const FLAG_0X8000: i32 = 0x8000;
    pub const FLAG_IS_SPOTLIGHT: i32 = 0x20000;

    pub fn from_le_unsized(buf: &[u8]) -> Result<Self, VolitionError> {
        check_fits_buf::<Self>(buf)?;
        Self::from_le_bytes(buf[..size_of::<Self>()].try_into().unwrap())
    }

    pub fn from_le_bytes(buf: &[u8; size_of::<Self>()]) -> Result<Self, VolitionError> {
        let flags = read_i32_le(buf, 0x00);
        if flags & !0x2_AFF8 != 0 {
            return Err(VolitionError::ExpectedExactValue {
                field: "Light::flags contains unknown bits",
                expected: 0,
                got: flags,
            });
        }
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
            flags,
            unk_0x04,
            color: Vector::from_le_unsized(&buf[0x08..])?,
            unk_0x14: read_f32_le(buf, 0x14),
            unk_0x18: read_u32_le(buf, 0x18),
            unk_0x1c: read_u32_le(buf, 0x1c),
            num_brightness_keyframes: read_u32_le(buf, 0x20),
            ptr_0x24,
            num_unkshorts: read_i32_le(buf, 0x28),
            ptr_0x2c,
            unk_0x30: read_f32_le(buf, 0x30),
            unk_0x34: read_f32_le(buf, 0x34),
            unk_0x38: read_f32_le(buf, 0x38),
            position: Vector::from_le_unsized(&buf[0x3c..])?,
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
            inner_cone_half_angle: read_f32_le(buf, 0x6c),
            outer_cone_half_angle: read_f32_le(buf, 0x70),
            inner_radius: read_f32_le(buf, 0x74),
            outer_radius: read_f32_le(buf, 0x78),
            fade_distance: read_f32_le(buf, 0x7c),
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
        bytes[0x20..0x24].copy_from_slice(&self.num_brightness_keyframes.to_le_bytes());
        bytes[0x24..0x28].copy_from_slice(&self.ptr_0x24.to_le_bytes());
        bytes[0x28..0x2c].copy_from_slice(&self.num_unkshorts.to_le_bytes());
        bytes[0x2c..0x30].copy_from_slice(&self.ptr_0x2c.to_le_bytes());
        bytes[0x30..0x34].copy_from_slice(&self.unk_0x30.to_le_bytes());
        bytes[0x34..0x38].copy_from_slice(&self.unk_0x34.to_le_bytes());
        bytes[0x38..0x3c].copy_from_slice(&self.unk_0x38.to_le_bytes());
        bytes[0x3c..0x48].copy_from_slice(&self.position.to_le_bytes());
        bytes[0x48..0x4c].copy_from_slice(&self.rotation[0].to_le_bytes());
        bytes[0x4c..0x50].copy_from_slice(&self.rotation[1].to_le_bytes());
        bytes[0x50..0x54].copy_from_slice(&self.rotation[2].to_le_bytes());
        bytes[0x54..0x58].copy_from_slice(&self.rotation[3].to_le_bytes());
        bytes[0x58..0x5c].copy_from_slice(&self.rotation[4].to_le_bytes());
        bytes[0x5c..0x60].copy_from_slice(&self.rotation[5].to_le_bytes());
        bytes[0x60..0x64].copy_from_slice(&self.rotation[6].to_le_bytes());
        bytes[0x64..0x68].copy_from_slice(&self.rotation[7].to_le_bytes());
        bytes[0x68..0x6c].copy_from_slice(&self.rotation[8].to_le_bytes());
        bytes[0x6c..0x70].copy_from_slice(&self.inner_cone_half_angle.to_le_bytes());
        bytes[0x70..0x74].copy_from_slice(&self.outer_cone_half_angle.to_le_bytes());
        bytes[0x74..0x78].copy_from_slice(&self.inner_radius.to_le_bytes());
        bytes[0x78..0x7c].copy_from_slice(&self.outer_radius.to_le_bytes());
        bytes[0x7c..0x80].copy_from_slice(&self.fade_distance.to_le_bytes());
        bytes[0x80..0x84].copy_from_slice(&self.ptr_0x80.to_le_bytes());
        bytes[0x84..0x88].copy_from_slice(&self.parent_object_idx.to_le_bytes());
        bytes[0x88..0x8c].copy_from_slice(&self.unk_0x88.to_le_bytes());
        bytes[0x8c..0x90].copy_from_slice(&self.unk_0x8c.to_le_bytes());
        bytes[0x90..0x94].copy_from_slice(&self.unk_0x90.to_le_bytes());

        bytes
    }

    pub fn calc_bounds(&self) -> AABB {
        // TODO: Spotlight cone
        let min = self.position - Vector::ONE * self.outer_radius;
        let max = self.position + Vector::ONE * self.outer_radius;
        AABB { min, max }
    }
}

/// Rearranged for hand editing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LightRearranged {
    pub name: String,

    pub invert_draw_dist: bool,
    /// Fading works with parented lights, but is kinda pointless since the parent being invisible
    /// will also hide it.
    pub fade_enabled: bool,
    pub disable_at_daytime: bool,
    /// 95% of these lights don't have a parent.
    pub flag_0x40: bool,
    /// disables light?
    pub flag_0x80: bool,
    pub light_world: bool,
    pub light_characters: bool,
    pub cast_world_shadows: bool,
    pub cast_character_shadows: bool,
    /// Only in 9 sample lights??
    pub flag_0x2000: bool,
    pub flag_0x8000: bool,
    pub is_spotlight: bool,

    pub color: Vector,
    pub unk_0x14: f32,
    pub unk_0x18: u32,
    pub unk_0x1c: u32,
    /// Animated brightness. Make your lights flicker!
    pub brightness_keyframes: Vec<f32>,
    pub unkshorts: Vec<u16>,
    /// Sometimes count is negative, treated as absolute value. Wtf is this bullshit?
    pub num_unkshorts_neg: bool,
    pub unk_0x30: f32,
    pub unk_0x34: f32,
    pub unk_0x38: f32,
    pub position: Vector,
    /// Rotation matrix, scaling seems to do nothing.
    pub rotation: [f32; 9],
    /// Spotlight cone shape. In radians.
    pub inner_cone_half_angle: f32,
    /// Spotlight cone shape. In radians.
    pub outer_cone_half_angle: f32,
    pub inner_radius: f32,
    pub outer_radius: f32,
    /// Enabled by `fade_enabled`
    pub fade_distance: f32,
    pub parent_object_idx: i32,
    pub unk_0x88: f32,
    /// Correlates with `invert_draw_dist`
    /// never nonzero unless set
    pub unk_0x8c: i32,
    /// Values 1..=3, only nonzero with `disable_at_daytime`.
    pub unk_0x90: i32,

    pub included_in_unknown_array: bool,
}

impl LightRearranged {
    fn flags(&self) -> i32 {
        let mut flags = 0;
        if self.invert_draw_dist {
            flags |= Light::FLAG_INVERT_DRAW_DIST;
        }
        if self.fade_enabled {
            flags |= Light::FLAG_FADE_ENABLED;
        }
        if self.disable_at_daytime {
            flags |= Light::FLAG_DISABLE_AT_DAYTIME;
        }
        if self.flag_0x40 {
            flags |= Light::FLAG_0X40;
        }
        if self.flag_0x80 {
            flags |= Light::FLAG_0X80;
        }
        if self.light_world {
            flags |= Light::FLAG_LIGHT_WORLD;
        }
        if self.light_characters {
            flags |= Light::FLAG_LIGHT_CHARACTERS;
        }
        if self.cast_world_shadows {
            flags |= Light::FLAG_CAST_WORLD_SHADOWS;
        }
        if self.cast_character_shadows {
            flags |= Light::FLAG_CAST_CHARACTER_SHADOWS;
        }
        if self.flag_0x2000 {
            flags |= Light::FLAG_0X2000;
        }
        if self.flag_0x8000 {
            flags |= Light::FLAG_0X8000;
        }
        if self.is_spotlight {
            flags |= Light::FLAG_IS_SPOTLIGHT;
        }
        flags
    }

    pub fn new(
        light: &Light,
        name: String,
        brightness_keyframes: Vec<f32>,
        unkshorts: Vec<u16>,
        included_in_unknown_array: bool,
    ) -> Self {
        Self {
            name,
            invert_draw_dist: light.flags & Light::FLAG_INVERT_DRAW_DIST != 0,
            fade_enabled: light.flags & Light::FLAG_FADE_ENABLED != 0,
            disable_at_daytime: light.flags & Light::FLAG_DISABLE_AT_DAYTIME != 0,
            flag_0x40: light.flags & Light::FLAG_0X40 != 0,
            flag_0x80: light.flags & Light::FLAG_0X80 != 0,
            light_world: light.flags & Light::FLAG_LIGHT_WORLD != 0,
            light_characters: light.flags & Light::FLAG_LIGHT_CHARACTERS != 0,
            cast_world_shadows: light.flags & Light::FLAG_CAST_WORLD_SHADOWS != 0,
            cast_character_shadows: light.flags & Light::FLAG_CAST_CHARACTER_SHADOWS != 0,
            flag_0x2000: light.flags & Light::FLAG_0X2000 != 0,
            flag_0x8000: light.flags & Light::FLAG_0X8000 != 0,
            is_spotlight: light.flags & Light::FLAG_IS_SPOTLIGHT != 0,
            color: light.color,
            unk_0x14: light.unk_0x14,
            unk_0x18: light.unk_0x18,
            unk_0x1c: light.unk_0x1c,
            brightness_keyframes,
            unkshorts,
            num_unkshorts_neg: light.num_unkshorts < 0,
            unk_0x30: light.unk_0x30,
            unk_0x34: light.unk_0x34,
            unk_0x38: light.unk_0x38,
            position: light.position,
            rotation: light.rotation,
            inner_cone_half_angle: light.inner_cone_half_angle,
            outer_cone_half_angle: light.outer_cone_half_angle,
            inner_radius: light.inner_radius,
            outer_radius: light.outer_radius,
            fade_distance: light.fade_distance,
            parent_object_idx: light.parent_object_idx,
            unk_0x88: light.unk_0x88,
            unk_0x8c: light.unk_0x8c,
            unk_0x90: light.unk_0x90,
            included_in_unknown_array,
        }
    }

    pub fn to_light(&self) -> Light {
        Light {
            flags: self.flags(),
            unk_0x04: 0,
            color: self.color,
            unk_0x14: self.unk_0x14,
            unk_0x18: self.unk_0x18,
            unk_0x1c: self.unk_0x1c,
            num_brightness_keyframes: self.brightness_keyframes.len() as u32,
            ptr_0x24: -1,
            num_unkshorts: if self.num_unkshorts_neg {
                -(self.unkshorts.len() as i32)
            } else {
                self.unkshorts.len() as i32
            },
            ptr_0x2c: -1,
            unk_0x30: self.unk_0x30,
            unk_0x34: self.unk_0x34,
            unk_0x38: self.unk_0x38,
            position: self.position,
            rotation: self.rotation,
            inner_cone_half_angle: self.inner_cone_half_angle,
            outer_cone_half_angle: self.outer_cone_half_angle,
            inner_radius: self.inner_radius,
            outer_radius: self.outer_radius,
            fade_distance: self.fade_distance,
            ptr_0x80: -1,
            parent_object_idx: self.parent_object_idx,
            unk_0x88: self.unk_0x88,
            unk_0x8c: self.unk_0x8c,
            unk_0x90: self.unk_0x90,
        }
    }
}
