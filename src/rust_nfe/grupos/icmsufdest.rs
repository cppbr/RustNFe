// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct IcmsUFDest {
    vbcufdest: f64,
    vbcfcpufdest: f64,
    pfcpufdest: f64,
    picmsufdest: f64,
    picmsinter: f64,
    picmsinterpart: f64,
    vfcpufdest: f64,
    vicmsufdest: f64,
    vicmsufremet: f64,
}

impl IcmsUFDest {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vbcufdest(&self) -> f64 {
        self.vbcufdest
    }

    pub fn set_vbcufdest(&mut self, vbcufdest: f64) {
        self.vbcufdest = vbcufdest;
    }

    pub fn vbcfcpufdest(&self) -> f64 {
        self.vbcfcpufdest
    }

    pub fn set_vbcfcpufdest(&mut self, vbcfcpufdest: f64) {
        self.vbcfcpufdest = vbcfcpufdest;
    }

    pub fn pfcpufdest(&self) -> f64 {
        self.pfcpufdest
    }

    pub fn set_pfcpufdest(&mut self, pfcpufdest: f64) {
        self.pfcpufdest = pfcpufdest;
    }

    pub fn picmsufdest(&self) -> f64 {
        self.picmsufdest
    }

    pub fn set_picmsufdest(&mut self, picmsufdest: f64) {
        self.picmsufdest = picmsufdest;
    }

    pub fn picmsinter(&self) -> f64 {
        self.picmsinter
    }

    pub fn set_picmsinter(&mut self, picmsinter: f64) {
        self.picmsinter = picmsinter;
    }

    pub fn picmsinterpart(&self) -> f64 {
        self.picmsinterpart
    }

    pub fn set_picmsinterpart(&mut self, picmsinterpart: f64) {
        self.picmsinterpart = picmsinterpart;
    }

    pub fn vfcpufdest(&self) -> f64 {
        self.vfcpufdest
    }

    pub fn set_vfcpufdest(&mut self, vfcpufdest: f64) {
        self.vfcpufdest = vfcpufdest;
    }

    pub fn vicmsufdest(&self) -> f64 {
        self.vicmsufdest
    }

    pub fn set_vicmsufdest(&mut self, vicmsufdest: f64) {
        self.vicmsufdest = vicmsufdest;
    }

    pub fn vicmsufremet(&self) -> f64 {
        self.vicmsufremet
    }

    pub fn set_vicmsufremet(&mut self, vicmsufremet: f64) {
        self.vicmsufremet = vicmsufremet;
    }
}
