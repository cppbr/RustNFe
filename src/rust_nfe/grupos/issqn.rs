// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::base::utilitario::quase_zero;
use crate::convnf::{IndISS, IndIncentivo};

#[derive(Debug, Clone, Default)]
pub struct IssQN {
    vbc: f64,
    valiq: f64,
    vissqn: f64,
    cmunfg: i32,
    clistserv: String,
    vdeducao: f64,
    voutro: f64,
    vdescincond: f64,
    vdesccond: f64,
    vissret: f64,
    indiss: IndISS,
    cservico: String,
    cmun: i32,
    cpais: i32,
    nprocesso: String,
    indincentivo: IndIncentivo,
}

impl IssQN {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vbc)
            && quase_zero(self.valiq)
            && quase_zero(self.vissqn)
            && self.cmunfg == 0
            && self.clistserv.is_empty()
            && quase_zero(self.vdeducao)
            && quase_zero(self.voutro)
            && quase_zero(self.vdescincond)
            && quase_zero(self.vdesccond)
            && quase_zero(self.vissret)
            && self.indiss == IndISS::None
            && self.cservico.is_empty()
            && self.cmun == 0
            && self.cpais == 0
            && self.nprocesso.is_empty()
            && self.indincentivo == IndIncentivo::None
    }

    pub fn vbc(&self) -> f64 {
        self.vbc
    }

    pub fn set_vbc(&mut self, vbc: f64) {
        self.vbc = vbc;
    }

    pub fn valiq(&self) -> f64 {
        self.valiq
    }

    pub fn set_valiq(&mut self, valiq: f64) {
        self.valiq = valiq;
    }

    pub fn vissqn(&self) -> f64 {
        self.vissqn
    }

    pub fn set_vissqn(&mut self, vissqn: f64) {
        self.vissqn = vissqn;
    }

    pub fn cmunfg(&self) -> i32 {
        self.cmunfg
    }

    pub fn set_cmunfg(&mut self, cmunfg: i32) {
        self.cmunfg = cmunfg;
    }

    pub fn clistserv(&self) -> &str {
        &self.clistserv
    }

    pub fn set_clistserv(&mut self, clistserv: impl Into<String>) {
        self.clistserv = clistserv.into();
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

    pub fn indiss(&self) -> IndISS {
        self.indiss
    }

    pub fn set_indiss(&mut self, indiss: IndISS) {
        self.indiss = indiss;
    }

    pub fn cservico(&self) -> &str {
        &self.cservico
    }

    pub fn set_cservico(&mut self, cservico: impl Into<String>) {
        self.cservico = cservico.into();
    }

    pub fn cmun(&self) -> i32 {
        self.cmun
    }

    pub fn set_cmun(&mut self, cmun: i32) {
        self.cmun = cmun;
    }

    pub fn cpais(&self) -> i32 {
        self.cpais
    }

    pub fn set_cpais(&mut self, cpais: i32) {
        self.cpais = cpais;
    }

    pub fn nprocesso(&self) -> &str {
        &self.nprocesso
    }

    pub fn set_nprocesso(&mut self, nprocesso: impl Into<String>) {
        self.nprocesso = nprocesso.into();
    }

    pub fn indincentivo(&self) -> IndIncentivo {
        self.indincentivo
    }

    pub fn set_indincentivo(&mut self, indincentivo: IndIncentivo) {
        self.indincentivo = indincentivo;
    }
}
