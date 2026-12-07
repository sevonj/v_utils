// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use crate::hash::crc_volition;

/// Limited to shaders encountered in smesh/cmesh for now.
pub enum Sr2Shader {
    BbCarpaint1Mc,
    BbChrome1Mc,
    BbCloth1Mc,
    BbCloth2Mc,
    BbFlatreflect1Mc,
    BbGlass1Mc,
    BbMakeup1Mc,
    BbParallax1Mc,
    BbSimple1Mc,
    BbSimple3Mc,
    BbSimpledecal1Mc,
    BbStandardMc,
    BbStandardNsMc,
    BbTattoo1Mc,
    Sr2Bink1Mc,
    Sr2Distantpedestrian1Mc,
    Sr2Hair2Mc,
    Sr2Hair3Mc,
    Sr2PixelateMc,
    Sr2Simplediffuse1Mc,
    Sr2Simplediffuse1S,
    Sr2Skin1Mc,
    Sr2TwotonediffusedecalMc,
    SrTwotonediffuseMc,
    StencilshadowCpuMc,
}

impl TryFrom<u32> for Sr2Shader {
    type Error = ();

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        use Sr2Shader::*;
        match value {
            2827790202 => Ok(BbCarpaint1Mc),
            1728667268 => Ok(BbChrome1Mc),
            4215849357 => Ok(BbCloth1Mc),
            3925700195 => Ok(BbCloth2Mc),
            552110431 => Ok(BbFlatreflect1Mc),
            4239293943 => Ok(BbGlass1Mc),
            1432499494 => Ok(BbMakeup1Mc),
            2502601702 => Ok(BbParallax1Mc),
            2827867946 => Ok(BbSimple1Mc),
            42213281 => Ok(BbSimple3Mc),
            4188262496 => Ok(BbSimpledecal1Mc),
            2073486222 => Ok(BbStandardMc),
            3050270127 => Ok(BbStandardNsMc),
            2853571159 => Ok(BbTattoo1Mc),
            2437011968 => Ok(Sr2Bink1Mc),
            794617553 => Ok(Sr2Distantpedestrian1Mc),
            1362027018 => Ok(Sr2Hair2Mc),
            3918693743 => Ok(Sr2Hair3Mc),
            287768769 => Ok(Sr2PixelateMc),
            2803512210 => Ok(Sr2Simplediffuse1Mc),
            2266681060 => Ok(Sr2Simplediffuse1S),
            1663714644 => Ok(Sr2Skin1Mc),
            4158301635 => Ok(Sr2TwotonediffusedecalMc),
            2273991382 => Ok(SrTwotonediffuseMc),
            2591023112 => Ok(StencilshadowCpuMc),
            _ => Err(()),
        }
    }
}

impl TryFrom<&str> for Sr2Shader {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::try_from(crc_volition(value))
    }
}

impl Into<u32> for Sr2Shader {
    fn into(self) -> u32 {
        use Sr2Shader::*;
        match self {
            BbCarpaint1Mc => 2827790202,
            BbChrome1Mc => 1728667268,
            BbCloth1Mc => 4215849357,
            BbCloth2Mc => 3925700195,
            BbFlatreflect1Mc => 552110431,
            BbGlass1Mc => 4239293943,
            BbMakeup1Mc => 1432499494,
            BbParallax1Mc => 2502601702,
            BbSimple1Mc => 2827867946,
            BbSimple3Mc => 42213281,
            BbSimpledecal1Mc => 4188262496,
            BbStandardMc => 2073486222,
            BbStandardNsMc => 3050270127,
            BbTattoo1Mc => 2853571159,
            Sr2Bink1Mc => 2437011968,
            Sr2Distantpedestrian1Mc => 794617553,
            Sr2Hair2Mc => 1362027018,
            Sr2Hair3Mc => 3918693743,
            Sr2PixelateMc => 287768769,
            Sr2Simplediffuse1Mc => 2803512210,
            Sr2Simplediffuse1S => 2266681060,
            Sr2Skin1Mc => 1663714644,
            Sr2TwotonediffusedecalMc => 4158301635,
            SrTwotonediffuseMc => 2273991382,
            StencilshadowCpuMc => 2591023112,
        }
    }
}

impl Into<&'static str> for Sr2Shader {
    fn into(self) -> &'static str {
        use Sr2Shader::*;
        match self {
            BbCarpaint1Mc => "bb_carpaint1_mc",
            BbChrome1Mc => "bb_chrome1_mc",
            BbCloth1Mc => "bb_cloth1_mc",
            BbCloth2Mc => "bb_cloth2_mc",
            BbFlatreflect1Mc => "bb_flatreflect1_mc",
            BbGlass1Mc => "bb_glass1_mc",
            BbMakeup1Mc => "bb_makeup1_mc",
            BbParallax1Mc => "bb_parallax1_mc",
            BbSimple1Mc => "bb_simple1_mc",
            BbSimple3Mc => "bb_simple3_mc",
            BbSimpledecal1Mc => "bb_simpledecal1_mc",
            BbStandardMc => "bb_standard_mc",
            BbStandardNsMc => "bb_standard_ns_mc",
            BbTattoo1Mc => "bb_tattoo1_mc",
            Sr2Bink1Mc => "sr2_bink1_mc",
            Sr2Distantpedestrian1Mc => "sr2_distantpedestrian1_mc",
            Sr2Hair2Mc => "sr2_hair2_mc",
            Sr2Hair3Mc => "sr2_hair3_mc",
            Sr2PixelateMc => "sr2_pixelate_mc",
            Sr2Simplediffuse1Mc => "sr2_simplediffuse1_mc",
            Sr2Simplediffuse1S => "sr2_simplediffuse1_s",
            Sr2Skin1Mc => "sr2_skin1_mc",
            Sr2TwotonediffusedecalMc => "sr2_twotonediffusedecal_mc",
            SrTwotonediffuseMc => "sr_twotonediffuse_mc",
            StencilshadowCpuMc => "stencilshadow_cpu_mc",
        }
    }
}
