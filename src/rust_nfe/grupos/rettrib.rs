// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct RetTrib {
    vretpis: f64,
    vretcofins: f64,
    vretcsll: f64,
    vbcirrf: f64,
    virrf: f64,
    vbcretprev: f64,
    vretprev: f64,
}

impl RetTrib {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vretpis(&self) -> f64 {
        self.vretpis
    }

    pub fn set_vretpis(&mut self, vretpis: f64) {
        self.vretpis = vretpis;
    }

    pub fn vretcofins(&self) -> f64 {
        self.vretcofins
    }

    pub fn set_vretcofins(&mut self, vretcofins: f64) {
        self.vretcofins = vretcofins;
    }

    pub fn vretcsll(&self) -> f64 {
        self.vretcsll
    }

    pub fn set_vretcsll(&mut self, vretcsll: f64) {
        self.vretcsll = vretcsll;
    }

    pub fn vbcirrf(&self) -> f64 {
        self.vbcirrf
    }

    pub fn set_vbcirrf(&mut self, vbcirrf: f64) {
        self.vbcirrf = vbcirrf;
    }

    pub fn virrf(&self) -> f64 {
        self.virrf
    }

    pub fn set_virrf(&mut self, virrf: f64) {
        self.virrf = virrf;
    }

    pub fn vbcretprev(&self) -> f64 {
        self.vbcretprev
    }

    pub fn set_vbcretprev(&mut self, vbcretprev: f64) {
        self.vbcretprev = vbcretprev;
    }

    pub fn vretprev(&self) -> f64 {
        self.vretprev
    }

    pub fn set_vretprev(&mut self, vretprev: f64) {
        self.vretprev = vretprev;
    }
}
