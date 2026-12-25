// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::base::utilitario::quase_zero;

/// UB01 - Informações do Imposto Seletivo (NT 2025.002)
#[derive(Debug, Clone, Default)]
pub struct Is {
    cstis: String,
    cclasstribis: String,
    vbcis: f64,
    pis: f64,
    adremis: f64,
    utrib: String,
    qtrib: f64,
    vis: f64,
}

impl Is {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.cstis.is_empty()
            && self.cclasstribis.is_empty()
            && quase_zero(self.vbcis)
            && quase_zero(self.pis)
            && quase_zero(self.adremis)
            && self.utrib.is_empty()
            && quase_zero(self.qtrib)
            && quase_zero(self.vis)
    }

    pub fn cstis(&self) -> &str {
        &self.cstis
    }

    pub fn set_cstis(&mut self, cstis: impl Into<String>) {
        self.cstis = cstis.into();
    }

    pub fn cclasstribis(&self) -> &str {
        &self.cclasstribis
    }

    pub fn set_cclasstribis(&mut self, cclasstribis: impl Into<String>) {
        self.cclasstribis = cclasstribis.into();
    }

    pub fn vbcis(&self) -> f64 {
        self.vbcis
    }

    pub fn set_vbcis(&mut self, vbcis: f64) {
        self.vbcis = vbcis;
    }

    pub fn pis(&self) -> f64 {
        self.pis
    }

    pub fn set_pis(&mut self, pis: f64) {
        self.pis = pis;
    }

    pub fn adremis(&self) -> f64 {
        self.adremis
    }

    pub fn set_adremis(&mut self, adremis: f64) {
        self.adremis = adremis;
    }

    pub fn utrib(&self) -> &str {
        &self.utrib
    }

    pub fn set_utrib(&mut self, utrib: impl Into<String>) {
        self.utrib = utrib.into();
    }

    pub fn qtrib(&self) -> f64 {
        self.qtrib
    }

    pub fn set_qtrib(&mut self, qtrib: f64) {
        self.qtrib = qtrib;
    }

    pub fn vis(&self) -> f64 {
        self.vis
    }

    pub fn set_vis(&mut self, vis: f64) {
        self.vis = vis;
    }
}
