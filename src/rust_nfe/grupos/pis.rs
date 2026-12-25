// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::convnf::CstPIS;

#[derive(Debug, Clone, Default)]
pub struct Pis {
    cst: CstPIS,
    vbc: f64,
    ppis: f64,
    vpis: f64,
    qbcprod: f64,
    valiqprod: f64,
}

impl Pis {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn cst(&self) -> CstPIS {
        self.cst
    }

    pub fn set_cst(&mut self, cst: CstPIS) {
        self.cst = cst;
    }

    pub fn vbc(&self) -> f64 {
        self.vbc
    }

    pub fn set_vbc(&mut self, vbc: f64) {
        self.vbc = vbc;
    }

    pub fn ppis(&self) -> f64 {
        self.ppis
    }

    pub fn set_ppis(&mut self, ppis: f64) {
        self.ppis = ppis;
    }

    pub fn vpis(&self) -> f64 {
        self.vpis
    }

    pub fn set_vpis(&mut self, vpis: f64) {
        self.vpis = vpis;
    }

    pub fn qbcprod(&self) -> f64 {
        self.qbcprod
    }

    pub fn set_qbcprod(&mut self, qbcprod: f64) {
        self.qbcprod = qbcprod;
    }

    pub fn valiqprod(&self) -> f64 {
        self.valiqprod
    }

    pub fn set_valiqprod(&mut self, valiqprod: f64) {
        self.valiqprod = valiqprod;
    }
}
