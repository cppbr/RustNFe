// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::convnf::CRegTrib;

#[derive(Debug, Clone, Default)]
pub struct IssQNtot {
    vserv: f64,
    vbc: f64,
    viss: f64,
    vpis: f64,
    vcofins: f64,
    dcompet: Option<String>,
    vdeducao: f64,
    voutro: f64,
    vdescincond: f64,
    vdesccond: f64,
    vissret: f64,
    cregtrib: CRegTrib,
}

impl IssQNtot {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vserv(&self) -> f64 {
        self.vserv
    }

    pub fn set_vserv(&mut self, vserv: f64) {
        self.vserv = vserv;
    }

    pub fn vbc(&self) -> f64 {
        self.vbc
    }

    pub fn set_vbc(&mut self, vbc: f64) {
        self.vbc = vbc;
    }

    pub fn viss(&self) -> f64 {
        self.viss
    }

    pub fn set_viss(&mut self, viss: f64) {
        self.viss = viss;
    }

    pub fn vpis(&self) -> f64 {
        self.vpis
    }

    pub fn set_vpis(&mut self, vpis: f64) {
        self.vpis = vpis;
    }

    pub fn vcofins(&self) -> f64 {
        self.vcofins
    }

    pub fn set_vcofins(&mut self, vcofins: f64) {
        self.vcofins = vcofins;
    }

    pub fn dcompet(&self) -> Option<&str> {
        self.dcompet.as_deref()
    }

    pub fn set_dcompet(&mut self, dcompet: Option<String>) {
        self.dcompet = dcompet;
    }

    pub fn vdeducao(&self) -> f64 {
        self.vdeducao
    }

    pub fn set_vdeducao(&mut self, vdeducao: f64) {
        self.vdeducao = vdeducao;
    }

    pub fn voutro(&self) -> f64 {
        self.voutro
    }

    pub fn set_voutro(&mut self, voutro: f64) {
        self.voutro = voutro;
    }

    pub fn vdescincond(&self) -> f64 {
        self.vdescincond
    }

    pub fn set_vdescincond(&mut self, vdescincond: f64) {
        self.vdescincond = vdescincond;
    }

    pub fn vdesccond(&self) -> f64 {
        self.vdesccond
    }

    pub fn set_vdesccond(&mut self, vdesccond: f64) {
        self.vdesccond = vdesccond;
    }

    pub fn vissret(&self) -> f64 {
        self.vissret
    }

    pub fn set_vissret(&mut self, vissret: f64) {
        self.vissret = vissret;
    }

    pub fn cregtrib(&self) -> CRegTrib {
        self.cregtrib
    }

    pub fn set_cregtrib(&mut self, cregtrib: CRegTrib) {
        self.cregtrib = cregtrib;
    }
}
