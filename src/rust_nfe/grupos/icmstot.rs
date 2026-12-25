// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct IcmsTot {
    vbc: f64,
    vicms: f64,
    vicmsdeson: f64,
    vfcpufdest: f64,
    vicmsufdest: f64,
    vicmsufremet: f64,
    vfcp: f64,
    vbcst: f64,
    vst: f64,
    vfcpst: f64,
    vfcpstret: f64,
    qbcmono: f64,
    vicmsmono: f64,
    qbcmonoreten: f64,
    vicmsmonoreten: f64,
    qbcmonoret: f64,
    vicmsmonoret: f64,
    vprod: f64,
    vfrete: f64,
    vseg: f64,
    vdesc: f64,
    vii: f64,
    vipi: f64,
    vipidevol: f64,
    vpis: f64,
    vcofins: f64,
    voutro: f64,
    vnf: f64,
    vtottrib: f64,
}

impl IcmsTot {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vbc(&self) -> f64 {
        self.vbc
    }

    pub fn set_vbc(&mut self, vbc: f64) {
        self.vbc = vbc;
    }

    pub fn vicms(&self) -> f64 {
        self.vicms
    }

    pub fn set_vicms(&mut self, vicms: f64) {
        self.vicms = vicms;
    }

    pub fn vicmsdeson(&self) -> f64 {
        self.vicmsdeson
    }

    pub fn set_vicmsdeson(&mut self, vicmsdeson: f64) {
        self.vicmsdeson = vicmsdeson;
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

    pub fn vfcp(&self) -> f64 {
        self.vfcp
    }

    pub fn set_vfcp(&mut self, vfcp: f64) {
        self.vfcp = vfcp;
    }

    pub fn vbcst(&self) -> f64 {
        self.vbcst
    }

    pub fn set_vbcst(&mut self, vbcst: f64) {
        self.vbcst = vbcst;
    }

    pub fn vst(&self) -> f64 {
        self.vst
    }

    pub fn set_vst(&mut self, vst: f64) {
        self.vst = vst;
    }

    pub fn vfcpst(&self) -> f64 {
        self.vfcpst
    }

    pub fn set_vfcpst(&mut self, vfcpst: f64) {
        self.vfcpst = vfcpst;
    }

    pub fn vfcpstret(&self) -> f64 {
        self.vfcpstret
    }

    pub fn set_vfcpstret(&mut self, vfcpstret: f64) {
        self.vfcpstret = vfcpstret;
    }

    pub fn qbcmono(&self) -> f64 {
        self.qbcmono
    }

    pub fn set_qbcmono(&mut self, qbcmono: f64) {
        self.qbcmono = qbcmono;
    }

    pub fn vicmsmono(&self) -> f64 {
        self.vicmsmono
    }

    pub fn set_vicmsmono(&mut self, vicmsmono: f64) {
        self.vicmsmono = vicmsmono;
    }

    pub fn qbcmonoreten(&self) -> f64 {
        self.qbcmonoreten
    }

    pub fn set_qbcmonoreten(&mut self, qbcmonoreten: f64) {
        self.qbcmonoreten = qbcmonoreten;
    }

    pub fn vicmsmonoreten(&self) -> f64 {
        self.vicmsmonoreten
    }

    pub fn set_vicmsmonoreten(&mut self, vicmsmonoreten: f64) {
        self.vicmsmonoreten = vicmsmonoreten;
    }

    pub fn qbcmonoret(&self) -> f64 {
        self.qbcmonoret
    }

    pub fn set_qbcmonoret(&mut self, qbcmonoret: f64) {
        self.qbcmonoret = qbcmonoret;
    }

    pub fn vicmsmonoret(&self) -> f64 {
        self.vicmsmonoret
    }

    pub fn set_vicmsmonoret(&mut self, vicmsmonoret: f64) {
        self.vicmsmonoret = vicmsmonoret;
    }

    pub fn vprod(&self) -> f64 {
        self.vprod
    }

    pub fn set_vprod(&mut self, vprod: f64) {
        self.vprod = vprod;
    }

    pub fn vfrete(&self) -> f64 {
        self.vfrete
    }

    pub fn set_vfrete(&mut self, vfrete: f64) {
        self.vfrete = vfrete;
    }

    pub fn vseg(&self) -> f64 {
        self.vseg
    }

    pub fn set_vseg(&mut self, vseg: f64) {
        self.vseg = vseg;
    }

    pub fn vdesc(&self) -> f64 {
        self.vdesc
    }

    pub fn set_vdesc(&mut self, vdesc: f64) {
        self.vdesc = vdesc;
    }

    pub fn vii(&self) -> f64 {
        self.vii
    }

    pub fn set_vii(&mut self, vii: f64) {
        self.vii = vii;
    }

    pub fn vipi(&self) -> f64 {
        self.vipi
    }

    pub fn set_vipi(&mut self, vipi: f64) {
        self.vipi = vipi;
    }

    pub fn vipidevol(&self) -> f64 {
        self.vipidevol
    }

    pub fn set_vipidevol(&mut self, vipidevol: f64) {
        self.vipidevol = vipidevol;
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

    pub fn voutro(&self) -> f64 {
        self.voutro
    }

    pub fn set_voutro(&mut self, voutro: f64) {
        self.voutro = voutro;
    }

    pub fn vnf(&self) -> f64 {
        self.vnf
    }

    pub fn set_vnf(&mut self, vnf: f64) {
        self.vnf = vnf;
    }

    pub fn vtottrib(&self) -> f64 {
        self.vtottrib
    }

    pub fn set_vtottrib(&mut self, vtottrib: f64) {
        self.vtottrib = vtottrib;
    }
}
