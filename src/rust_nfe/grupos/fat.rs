// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct Fat {
    nfat: String,
    vorig: f64,
    vdesc: f64,
    vliq: f64,
}

impl Fat {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nfat(&self) -> &str {
        &self.nfat
    }

    pub fn set_nfat(&mut self, nfat: impl Into<String>) {
        self.nfat = nfat.into();
    }

    pub fn vorig(&self) -> f64 {
        self.vorig
    }

    pub fn set_vorig(&mut self, vorig: f64) {
        self.vorig = vorig;
    }

    pub fn vdesc(&self) -> f64 {
        self.vdesc
    }

    pub fn set_vdesc(&mut self, vdesc: f64) {
        self.vdesc = vdesc;
    }

    pub fn vliq(&self) -> f64 {
        self.vliq
    }

    pub fn set_vliq(&mut self, vliq: f64) {
        self.vliq = vliq;
    }
}
