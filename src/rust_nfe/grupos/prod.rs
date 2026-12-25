// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::{Arma, Comb, DetExport, Di, GCred, IdentProd, Med, Rastro, VeicProd};
use crate::base::container::Container;
use crate::convnf::{CAtivSN, IndBemMovelUsado, IndEscala, IndTot, TpCredPresIBSZFM};

#[derive(Debug, Clone, Default)]
pub struct Prod {
    pub di: Container<Di>,
    pub detexport: Container<DetExport>,
    pub rastro: Container<Rastro>,
    pub veicprod: VeicProd,
    pub med: Med,
    pub arma: Container<Arma>,
    pub comb: Comb,
    pub gcred: Container<GCred>,
    // LC01
    pub identprod: IdentProd,
    // pertence a tag det H01 - Número do item
    nitem: i32,
    cprod: String,
    cean: String,
    cbarra: String,
    xprod: String,
    ncm: String,
    nve: Vec<String>,
    extipi: String,
    // I07
    ndpi: String,
    cfop: String,
    ucom: String,
    qcom: f64,
    vuncom: f64,
    vprod: f64,
    vuncomliq_informado: bool,
    // I11b
    vuncomliq: f64,
    vprodliq_informado: bool,
    // I11c
    vprodliq: f64,
    ceantrib: String,
    cbarratrib: String,
    utrib: String,
    qtrib: f64,
    vuntrib: f64,
    vfrete: f64,
    vseg: f64,
    vdesc: f64,
    voutro: f64,
    indtot: IndTot,
    cest: String,
    indescala: IndEscala,
    cnpjfab: String,
    cbenef: String,
    // I05k
    tpcredpresibszfm: TpCredPresIBSZFM,
    // I17c
    indbemmovelusado: IndBemMovelUsado,
    // I17d
    cativsn: CAtivSN,
    xped: String,
    nitemped: i32,
    nfci: String,
    nrecopi: String,
}

impl Prod {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nitem(&self) -> i32 {
        self.nitem
    }

    pub fn set_nitem(&mut self, nitem: i32) {
        self.nitem = nitem;
    }

    pub fn cprod(&self) -> &str {
        &self.cprod
    }

    pub fn set_cprod(&mut self, cprod: impl Into<String>) {
        self.cprod = cprod.into();
    }

    pub fn cean(&self) -> &str {
        &self.cean
    }

    pub fn set_cean(&mut self, cean: impl Into<String>) {
        self.cean = cean.into();
    }

    pub fn cbarra(&self) -> &str {
        &self.cbarra
    }

    pub fn set_cbarra(&mut self, cbarra: impl Into<String>) {
        self.cbarra = cbarra.into();
    }

    pub fn xprod(&self) -> &str {
        &self.xprod
    }

    pub fn set_xprod(&mut self, xprod: impl Into<String>) {
        self.xprod = xprod.into();
    }

    pub fn ncm(&self) -> &str {
        &self.ncm
    }

    pub fn set_ncm(&mut self, ncm: impl Into<String>) {
        self.ncm = ncm.into();
    }

    /// primeiro NVE informado
    pub fn nve(&self) -> &str {
        self.nve.first().map_or("", String::as_str)
    }

    /// substitui todos pelo informado
    pub fn set_nve(&mut self, nve: impl Into<String>) {
        let nve = nve.into();
        self.nve.clear();
        self.add_nve(&nve);
    }

    pub fn listanve(&self) -> &[String] {
        &self.nve
    }

    /// I05a - 0 a 8 ocorrências
    pub fn add_nve(&mut self, nve: impl Into<String>) {
        let nve = nve.into();
        if !nve.is_empty() {
            self.nve.push(nve);
        }
    }

    pub fn extipi(&self) -> &str {
        &self.extipi
    }

    pub fn set_extipi(&mut self, extipi: impl Into<String>) {
        self.extipi = extipi.into();
    }

    pub fn ndpi(&self) -> &str {
        &self.ndpi
    }

    pub fn set_ndpi(&mut self, ndpi: impl Into<String>) {
        self.ndpi = ndpi.into();
    }

    pub fn cfop(&self) -> &str {
        &self.cfop
    }

    pub fn set_cfop(&mut self, cfop: impl Into<String>) {
        self.cfop = cfop.into();
    }

    pub fn ucom(&self) -> &str {
        &self.ucom
    }

    pub fn set_ucom(&mut self, ucom: impl Into<String>) {
        self.ucom = ucom.into();
    }

    pub fn qcom(&self) -> f64 {
        self.qcom
    }

    pub fn set_qcom(&mut self, qcom: f64) {
        self.qcom = qcom;
    }

    pub fn vuncom(&self) -> f64 {
        self.vuncom
    }

    pub fn set_vuncom(&mut self, vuncom: f64) {
        self.vuncom = vuncom;
    }

    pub fn vprod(&self) -> f64 {
        self.vprod
    }

    pub fn set_vprod(&mut self, vprod: f64) {
        self.vprod = vprod;
    }

    /// Valores sem tributos (NT 2026.008): informar os dois. O zero informado é gerado.
    pub fn has_vuncomliq(&self) -> bool {
        self.vuncomliq_informado
    }

    pub fn vuncomliq(&self) -> f64 {
        self.vuncomliq
    }

    pub fn set_vuncomliq(&mut self, vuncomliq: f64) {
        self.vuncomliq_informado = true;
        self.vuncomliq = vuncomliq;
    }

    pub fn has_vprodliq(&self) -> bool {
        self.vprodliq_informado
    }

    pub fn vprodliq(&self) -> f64 {
        self.vprodliq
    }

    pub fn set_vprodliq(&mut self, vprodliq: f64) {
        self.vprodliq_informado = true;
        self.vprodliq = vprodliq;
    }

    pub fn ceantrib(&self) -> &str {
        &self.ceantrib
    }

    pub fn set_ceantrib(&mut self, ceantrib: impl Into<String>) {
        self.ceantrib = ceantrib.into();
    }

    pub fn cbarratrib(&self) -> &str {
        &self.cbarratrib
    }

    pub fn set_cbarratrib(&mut self, cbarratrib: impl Into<String>) {
        self.cbarratrib = cbarratrib.into();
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

    pub fn vuntrib(&self) -> f64 {
        self.vuntrib
    }

    pub fn set_vuntrib(&mut self, vuntrib: f64) {
        self.vuntrib = vuntrib;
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

    pub fn voutro(&self) -> f64 {
        self.voutro
    }

    pub fn set_voutro(&mut self, voutro: f64) {
        self.voutro = voutro;
    }

    pub fn indtot(&self) -> IndTot {
        self.indtot
    }

    pub fn set_indtot(&mut self, indtot: IndTot) {
        self.indtot = indtot;
    }

    pub fn cest(&self) -> &str {
        &self.cest
    }

    pub fn set_cest(&mut self, cest: impl Into<String>) {
        self.cest = cest.into();
    }

    pub fn indescala(&self) -> IndEscala {
        self.indescala
    }

    pub fn set_indescala(&mut self, indescala: IndEscala) {
        self.indescala = indescala;
    }

    pub fn cnpjfab(&self) -> &str {
        &self.cnpjfab
    }

    pub fn set_cnpjfab(&mut self, cnpjfab: impl Into<String>) {
        self.cnpjfab = cnpjfab.into();
    }

    pub fn cbenef(&self) -> &str {
        &self.cbenef
    }

    pub fn set_cbenef(&mut self, cbenef: impl Into<String>) {
        self.cbenef = cbenef.into();
    }

    pub fn tpcredpresibszfm(&self) -> TpCredPresIBSZFM {
        self.tpcredpresibszfm
    }

    pub fn set_tpcredpresibszfm(&mut self, tpcredpresibszfm: TpCredPresIBSZFM) {
        self.tpcredpresibszfm = tpcredpresibszfm;
    }

    pub fn indbemmovelusado(&self) -> IndBemMovelUsado {
        self.indbemmovelusado
    }

    pub fn set_indbemmovelusado(&mut self, indbemmovelusado: IndBemMovelUsado) {
        self.indbemmovelusado = indbemmovelusado;
    }

    pub fn cativsn(&self) -> CAtivSN {
        self.cativsn
    }

    pub fn set_cativsn(&mut self, cativsn: CAtivSN) {
        self.cativsn = cativsn;
    }

    pub fn xped(&self) -> &str {
        &self.xped
    }

    pub fn set_xped(&mut self, xped: impl Into<String>) {
        self.xped = xped.into();
    }

    pub fn nitemped(&self) -> i32 {
        self.nitemped
    }

    pub fn set_nitemped(&mut self, nitemped: i32) {
        self.nitemped = nitemped;
    }

    pub fn nfci(&self) -> &str {
        &self.nfci
    }

    pub fn set_nfci(&mut self, nfci: impl Into<String>) {
        self.nfci = nfci.into();
    }

    pub fn nrecopi(&self) -> &str {
        &self.nrecopi
    }

    pub fn set_nrecopi(&mut self, nrecopi: impl Into<String>) {
        self.nrecopi = nrecopi.into();
    }
}
