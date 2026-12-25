// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::{GCompraGov, GPagAntecipado, NFRef};
use crate::base::container::Container;
use crate::base::convdf::{ModeloDF, TpAmb};
use crate::convnf::{
    FinNFe, IdDest, IndFinal, IndIntermed, IndPres, ProcEmi, TpEmis, TpImp, TpNF, TpNFCredito,
    TpNFDebito,
};

#[derive(Debug, Clone)]
pub struct Ide {
    pub nfref: Container<NFRef>,
    // BB01
    pub gcompragov: GCompraGov,
    // BC01 - substituído por det->gPagAntecipado (VD01)
    pub gpagantecipado: GPagAntecipado,
    cuf: i32,
    cnf: i32,
    natop: String,
    r#mod: ModeloDF,
    serie: i32,
    nnf: i32,
    dhemi: Option<String>,
    dhsaient: Option<String>,
    // B10a
    dpreventrega: Option<String>,
    tpnf: TpNF,
    iddest: IdDest,
    cmunfg: i32,
    // B12a
    cmunfgibs: i32,
    tpimp: TpImp,
    tpemis: TpEmis,
    cdv: String,
    tpamb: TpAmb,
    finnfe: FinNFe,
    // B25.1
    tpnfdebito: TpNFDebito,
    // B25.2
    tpnfcredito: TpNFCredito,
    indfinal: IndFinal,
    indpres: IndPres,
    indintermed: IndIntermed,
    // B25d
    cindop: String,
    procemi: ProcEmi,
    verproc: String,
    dhcont: Option<String>,
    xjust: String,
}

impl Default for Ide {
    fn default() -> Self {
        Self {
            nfref: Default::default(),
            gcompragov: Default::default(),
            gpagantecipado: Default::default(),
            cuf: Default::default(),
            cnf: Default::default(),
            natop: Default::default(),
            r#mod: ModeloDF::NFe,
            serie: Default::default(),
            nnf: Default::default(),
            dhemi: Default::default(),
            dhsaient: Default::default(),
            dpreventrega: Default::default(),
            tpnf: Default::default(),
            iddest: Default::default(),
            cmunfg: Default::default(),
            cmunfgibs: Default::default(),
            tpimp: Default::default(),
            tpemis: Default::default(),
            cdv: Default::default(),
            tpamb: Default::default(),
            finnfe: Default::default(),
            tpnfdebito: Default::default(),
            tpnfcredito: Default::default(),
            indfinal: Default::default(),
            indpres: Default::default(),
            indintermed: Default::default(),
            cindop: Default::default(),
            procemi: Default::default(),
            verproc: Default::default(),
            dhcont: Default::default(),
            xjust: Default::default(),
        }
    }
}

impl Ide {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn cuf(&self) -> i32 {
        self.cuf
    }

    pub fn set_cuf(&mut self, cuf: i32) {
        self.cuf = cuf;
    }

    pub fn cnf(&self) -> i32 {
        self.cnf
    }

    pub fn set_cnf(&mut self, cnf: i32) {
        self.cnf = cnf;
    }

    pub fn natop(&self) -> &str {
        &self.natop
    }

    pub fn set_natop(&mut self, natop: impl Into<String>) {
        self.natop = natop.into();
    }

    pub fn r#mod(&self) -> ModeloDF {
        self.r#mod
    }

    pub fn set_mod(&mut self, r#mod: ModeloDF) {
        self.r#mod = r#mod;
    }

    pub fn serie(&self) -> i32 {
        self.serie
    }

    pub fn set_serie(&mut self, serie: i32) {
        self.serie = serie;
    }

    pub fn nnf(&self) -> i32 {
        self.nnf
    }

    pub fn set_nnf(&mut self, nnf: i32) {
        self.nnf = nnf;
    }

    pub fn dhemi(&self) -> Option<&str> {
        self.dhemi.as_deref()
    }

    pub fn set_dhemi(&mut self, dhemi: Option<String>) {
        self.dhemi = dhemi;
    }

    pub fn dhsaient(&self) -> Option<&str> {
        self.dhsaient.as_deref()
    }

    pub fn set_dhsaient(&mut self, dhsaient: Option<String>) {
        self.dhsaient = dhsaient;
    }

    pub fn dpreventrega(&self) -> Option<&str> {
        self.dpreventrega.as_deref()
    }

    pub fn set_dpreventrega(&mut self, dpreventrega: Option<String>) {
        self.dpreventrega = dpreventrega;
    }

    pub fn tpnf(&self) -> TpNF {
        self.tpnf
    }

    pub fn set_tpnf(&mut self, tpnf: TpNF) {
        self.tpnf = tpnf;
    }

    pub fn iddest(&self) -> IdDest {
        self.iddest
    }

    pub fn set_iddest(&mut self, iddest: IdDest) {
        self.iddest = iddest;
    }

    pub fn cmunfg(&self) -> i32 {
        self.cmunfg
    }

    pub fn set_cmunfg(&mut self, cmunfg: i32) {
        self.cmunfg = cmunfg;
    }

    pub fn cmunfgibs(&self) -> i32 {
        self.cmunfgibs
    }

    pub fn set_cmunfgibs(&mut self, cmunfgibs: i32) {
        self.cmunfgibs = cmunfgibs;
    }

    pub fn tpimp(&self) -> TpImp {
        self.tpimp
    }

    pub fn set_tpimp(&mut self, tpimp: TpImp) {
        self.tpimp = tpimp;
    }

    pub fn usa_danfe_simplificado_tipo2(&self) -> bool {
        self.r#mod == ModeloDF::NFe && self.tpimp == TpImp::SimplificadoTipo2
    }

    pub fn tpemis(&self) -> TpEmis {
        self.tpemis
    }

    pub fn set_tpemis(&mut self, tpemis: TpEmis) {
        self.tpemis = tpemis;
    }

    pub fn cdv(&self) -> &str {
        &self.cdv
    }

    pub fn set_cdv(&mut self, cdv: impl Into<String>) {
        self.cdv = cdv.into();
    }

    pub fn tpamb(&self) -> TpAmb {
        self.tpamb
    }

    pub fn set_tpamb(&mut self, tpamb: TpAmb) {
        self.tpamb = tpamb;
    }

    pub fn finnfe(&self) -> FinNFe {
        self.finnfe
    }

    pub fn set_finnfe(&mut self, finnfe: FinNFe) {
        self.finnfe = finnfe;
    }

    pub fn tpnfdebito(&self) -> TpNFDebito {
        self.tpnfdebito
    }

    pub fn set_tpnfdebito(&mut self, tpnfdebito: TpNFDebito) {
        self.tpnfdebito = tpnfdebito;
    }

    pub fn tpnfcredito(&self) -> TpNFCredito {
        self.tpnfcredito
    }

    pub fn set_tpnfcredito(&mut self, tpnfcredito: TpNFCredito) {
        self.tpnfcredito = tpnfcredito;
    }

    pub fn indfinal(&self) -> IndFinal {
        self.indfinal
    }

    pub fn set_indfinal(&mut self, indfinal: IndFinal) {
        self.indfinal = indfinal;
    }

    pub fn indpres(&self) -> IndPres {
        self.indpres
    }

    pub fn set_indpres(&mut self, indpres: IndPres) {
        self.indpres = indpres;
    }

    pub fn indintermed(&self) -> IndIntermed {
        self.indintermed
    }

    pub fn set_indintermed(&mut self, indintermed: IndIntermed) {
        self.indintermed = indintermed;
    }

    pub fn cindop(&self) -> &str {
        &self.cindop
    }

    pub fn set_cindop(&mut self, cindop: impl Into<String>) {
        self.cindop = cindop.into();
    }

    pub fn procemi(&self) -> ProcEmi {
        self.procemi
    }

    pub fn set_procemi(&mut self, procemi: ProcEmi) {
        self.procemi = procemi;
    }

    pub fn verproc(&self) -> &str {
        &self.verproc
    }

    pub fn set_verproc(&mut self, verproc: impl Into<String>) {
        self.verproc = verproc.into();
    }

    pub fn dhcont(&self) -> Option<&str> {
        self.dhcont.as_deref()
    }

    pub fn set_dhcont(&mut self, dhcont: Option<String>) {
        self.dhcont = dhcont;
    }

    pub fn xjust(&self) -> &str {
        &self.xjust
    }

    pub fn set_xjust(&mut self, xjust: impl Into<String>) {
        self.xjust = xjust.into();
    }
}
