// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::convnf::CstIPI;

#[derive(Debug, Clone, Default)]
pub struct Ipi {
    cnpjprod: String,
    cselo: String,
    qselo: i32,
    cenq: String,
    cst: CstIPI,
    vbc: f64,
    pipi: f64,
    qunid: f64,
    vunid: f64,
    vipi: f64,
}

impl Ipi {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn cnpjprod(&self) -> &str {
        &self.cnpjprod
    }

    pub fn set_cnpjprod(&mut self, cnpjprod: impl Into<String>) {
        self.cnpjprod = cnpjprod.into();
    }

    pub fn cselo(&self) -> &str {
        &self.cselo
    }

    pub fn set_cselo(&mut self, cselo: impl Into<String>) {
        self.cselo = cselo.into();
    }

    pub fn qselo(&self) -> i32 {
        self.qselo
    }

    pub fn set_qselo(&mut self, qselo: i32) {
        self.qselo = qselo;
    }

    pub fn cenq(&self) -> &str {
        &self.cenq
    }

    pub fn set_cenq(&mut self, cenq: impl Into<String>) {
        self.cenq = cenq.into();
    }

    pub fn cst(&self) -> CstIPI {
        self.cst
    }

    pub fn set_cst(&mut self, cst: CstIPI) {
        self.cst = cst;
    }

    pub fn vbc(&self) -> f64 {
        self.vbc
    }

    pub fn set_vbc(&mut self, vbc: f64) {
        self.vbc = vbc;
    }

    pub fn pipi(&self) -> f64 {
        self.pipi
    }

    pub fn set_pipi(&mut self, pipi: f64) {
        self.pipi = pipi;
    }

    pub fn qunid(&self) -> f64 {
        self.qunid
    }

    pub fn set_qunid(&mut self, qunid: f64) {
        self.qunid = qunid;
    }

    pub fn vunid(&self) -> f64 {
        self.vunid
    }

    pub fn set_vunid(&mut self, vunid: f64) {
        self.vunid = vunid;
    }

    pub fn vipi(&self) -> f64 {
        self.vipi
    }

    pub fn set_vipi(&mut self, vipi: f64) {
        self.vipi = vipi;
    }
}
