// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::convnf::IndTot;

#[derive(Debug, Clone, Default)]
pub struct CofinsST {
    vbc: f64,
    pcofins: f64,
    qbcprod: f64,
    valiqprod: f64,
    vcofins: f64,
    indsomacofinsst: IndTot,
}

impl CofinsST {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vbc(&self) -> f64 {
        self.vbc
    }

    pub fn set_vbc(&mut self, vbc: f64) {
        self.vbc = vbc;
    }

    pub fn pcofins(&self) -> f64 {
        self.pcofins
    }

    pub fn set_pcofins(&mut self, pcofins: f64) {
        self.pcofins = pcofins;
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

    pub fn vcofins(&self) -> f64 {
        self.vcofins
    }

    pub fn set_vcofins(&mut self, vcofins: f64) {
        self.vcofins = vcofins;
    }

    pub fn indsomacofinsst(&self) -> IndTot {
        self.indsomacofinsst
    }

    pub fn set_indsomacofinsst(&mut self, indsomacofinsst: IndTot) {
        self.indsomacofinsst = indsomacofinsst;
    }
}
