// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct RetTransp {
    vserv: f64,
    vbcret: f64,
    picmsret: f64,
    vicmsret: f64,
    cfop: String,
    cmunfg: i32,
}

impl RetTransp {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vserv(&self) -> f64 {
        self.vserv
    }

    pub fn set_vserv(&mut self, vserv: f64) {
        self.vserv = vserv;
    }

    pub fn vbcret(&self) -> f64 {
        self.vbcret
    }

    pub fn set_vbcret(&mut self, vbcret: f64) {
        self.vbcret = vbcret;
    }

    pub fn picmsret(&self) -> f64 {
        self.picmsret
    }

    pub fn set_picmsret(&mut self, picmsret: f64) {
        self.picmsret = picmsret;
    }

    pub fn vicmsret(&self) -> f64 {
        self.vicmsret
    }

    pub fn set_vicmsret(&mut self, vicmsret: f64) {
        self.vicmsret = vicmsret;
    }

    pub fn cfop(&self) -> &str {
        &self.cfop
    }

    pub fn set_cfop(&mut self, cfop: impl Into<String>) {
        self.cfop = cfop.into();
    }

    pub fn cmunfg(&self) -> i32 {
        self.cmunfg
    }

    pub fn set_cmunfg(&mut self, cmunfg: i32) {
        self.cmunfg = cmunfg;
    }
}
