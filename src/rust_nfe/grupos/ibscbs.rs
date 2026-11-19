// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::GIBSCBSMono;
use crate::convnf::{IndDoacao, TpALCZFMCBS, TpCredPresIBSZFM};

#[derive(Debug, Default)]
pub struct IbsCbs {
    pub gibscbs: GIBSCBS,
    pub gibscbsmono: GIBSCBSMono,
    pub gtransfcred: GTransfCred,
    pub gajustecompet: GAjusteCompet,
    pub gestornocred: GEstornoCred,
    pub gcredpresoper: GCredPresOper,
    pub gcredpresibszfm: GCredPresIBSZFM,
    cst: String,
    cclasstrib: String,
    inddoacao: IndDoacao,
}

impl IbsCbs {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn cst(&self) -> &str {
        &self.cst
    }

    pub fn set_cst(&mut self, cst: impl Into<String>) {
        self.cst = cst.into();
    }

    pub fn cclasstrib(&self) -> &str {
        &self.cclasstrib
    }

    pub fn set_cclasstrib(&mut self, cclasstrib: impl Into<String>) {
        self.cclasstrib = cclasstrib.into();
    }

    pub fn inddoacao(&self) -> IndDoacao {
        self.inddoacao
    }

    pub fn set_inddoacao(&mut self, inddoacao: IndDoacao) {
        self.inddoacao = inddoacao;
    }
}

#[derive(Debug, Default)]
pub struct GIBSCBS {
    pub gibsuf: GIBSUF,
    pub gibsmun: GIBSMun,
    pub gcbs: GCBS,
    pub gtribregular: GTribRegular,
    pub gtribcompragov: GTribCompraGov,
    vbc: f64,
    vibs: f64,
}

impl GIBSCBS {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vbc(&self) -> f64 {
        self.vbc
    }

    pub fn set_vbc(&mut self, vbc: f64) {
        self.vbc = vbc;
    }

    pub fn vibs(&self) -> f64 {
        self.vibs
    }

    pub fn set_vibs(&mut self, vibs: f64) {
        self.vibs = vibs;
    }
}

#[derive(Debug, Default)]
pub struct GIBSUF {
    pub gdif: GDif,
    pub gdevtrib: GDevTrib,
    pub gred: GRed,
    pibsuf: f64,
    vibsuf: f64,
}

impl GIBSUF {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn pibsuf(&self) -> f64 {
        self.pibsuf
    }

    pub fn set_pibsuf(&mut self, pibsuf: f64) {
        self.pibsuf = pibsuf;
    }

    pub fn vibsuf(&self) -> f64 {
        self.vibsuf
    }

    pub fn set_vibsuf(&mut self, vibsuf: f64) {
        self.vibsuf = vibsuf;
    }
}

#[derive(Debug, Default)]
pub struct GDif {
    pdif: f64,
    vdif: f64,
}

impl GDif {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn pdif(&self) -> f64 {
        self.pdif
    }

    pub fn set_pdif(&mut self, pdif: f64) {
        self.pdif = pdif;
    }

    pub fn vdif(&self) -> f64 {
        self.vdif
    }

    pub fn set_vdif(&mut self, vdif: f64) {
        self.vdif = vdif;
    }
}

#[derive(Debug, Default)]
pub struct GDevTrib {
    pdevtrib: f64,
    vdevtrib: f64,
}

impl GDevTrib {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn pdevtrib(&self) -> f64 {
        self.pdevtrib
    }

    pub fn set_pdevtrib(&mut self, pdevtrib: f64) {
        self.pdevtrib = pdevtrib;
    }

    pub fn vdevtrib(&self) -> f64 {
        self.vdevtrib
    }

    pub fn set_vdevtrib(&mut self, vdevtrib: f64) {
        self.vdevtrib = vdevtrib;
    }
}

#[derive(Debug, Default)]
pub struct GRed {
    predaliq: f64,
    paliqefet: f64,
}

impl GRed {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn predaliq(&self) -> f64 {
        self.predaliq
    }

    pub fn set_predaliq(&mut self, predaliq: f64) {
        self.predaliq = predaliq;
    }

    pub fn paliqefet(&self) -> f64 {
        self.paliqefet
    }

    pub fn set_paliqefet(&mut self, paliqefet: f64) {
        self.paliqefet = paliqefet;
    }
}

#[derive(Debug, Default)]
pub struct GIBSMun {
    pub gdif: GDif,
    pub gdevtrib: GDevTrib,
    pub gred: GRed,
    pibsmun: f64,
    vibsmun: f64,
}

impl GIBSMun {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn pibsmun(&self) -> f64 {
        self.pibsmun
    }

    pub fn set_pibsmun(&mut self, pibsmun: f64) {
        self.pibsmun = pibsmun;
    }

    pub fn vibsmun(&self) -> f64 {
        self.vibsmun
    }

    pub fn set_vibsmun(&mut self, vibsmun: f64) {
        self.vibsmun = vibsmun;
    }
}

#[derive(Debug, Default)]
pub struct GCBS {
    pub gdif: GDif,
    pub gdevtrib: GDevTrib,
    pub gred: GRed,
    pub galczfmcbs: GALCZFMCBS,
    pcbs: f64,
    vcbs: f64,
}

impl GCBS {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn pcbs(&self) -> f64 {
        self.pcbs
    }

    pub fn set_pcbs(&mut self, pcbs: f64) {
        self.pcbs = pcbs;
    }

    pub fn vcbs(&self) -> f64 {
        self.vcbs
    }

    pub fn set_vcbs(&mut self, vcbs: f64) {
        self.vcbs = vcbs;
    }
}

#[derive(Debug, Default)]
pub struct GALCZFMCBS {
    tpalczfmcbs: TpALCZFMCBS,
    nprocsuframa: String,
    paliqefetregcbs: f64,
    vtribregcbs: f64,
}

impl GALCZFMCBS {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn tpalczfmcbs(&self) -> TpALCZFMCBS {
        self.tpalczfmcbs
    }

    pub fn set_tpalczfmcbs(&mut self, tpalczfmcbs: TpALCZFMCBS) {
        self.tpalczfmcbs = tpalczfmcbs;
    }

    pub fn nprocsuframa(&self) -> &str {
        &self.nprocsuframa
    }

    pub fn set_nprocsuframa(&mut self, nprocsuframa: impl Into<String>) {
        self.nprocsuframa = nprocsuframa.into();
    }

    pub fn paliqefetregcbs(&self) -> f64 {
        self.paliqefetregcbs
    }

    pub fn set_paliqefetregcbs(&mut self, paliqefetregcbs: f64) {
        self.paliqefetregcbs = paliqefetregcbs;
    }

    pub fn vtribregcbs(&self) -> f64 {
        self.vtribregcbs
    }

    pub fn set_vtribregcbs(&mut self, vtribregcbs: f64) {
        self.vtribregcbs = vtribregcbs;
    }
}

#[derive(Debug, Default)]
pub struct GTribRegular {
    cstreg: String,
    cclasstribreg: String,
    paliqefetregibsuf: f64,
    vtribregibsuf: f64,
    paliqefetregibsmun: f64,
    vtribregibsmun: f64,
    paliqefetregcbs: f64,
    vtribregcbs: f64,
}

impl GTribRegular {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn cstreg(&self) -> &str {
        &self.cstreg
    }

    pub fn set_cstreg(&mut self, cstreg: impl Into<String>) {
        self.cstreg = cstreg.into();
    }

    pub fn cclasstribreg(&self) -> &str {
        &self.cclasstribreg
    }

    pub fn set_cclasstribreg(&mut self, cclasstribreg: impl Into<String>) {
        self.cclasstribreg = cclasstribreg.into();
    }

    pub fn paliqefetregibsuf(&self) -> f64 {
        self.paliqefetregibsuf
    }

    pub fn set_paliqefetregibsuf(&mut self, paliqefetregibsuf: f64) {
        self.paliqefetregibsuf = paliqefetregibsuf;
    }

    pub fn vtribregibsuf(&self) -> f64 {
        self.vtribregibsuf
    }

    pub fn set_vtribregibsuf(&mut self, vtribregibsuf: f64) {
        self.vtribregibsuf = vtribregibsuf;
    }

    pub fn paliqefetregibsmun(&self) -> f64 {
        self.paliqefetregibsmun
    }

    pub fn set_paliqefetregibsmun(&mut self, paliqefetregibsmun: f64) {
        self.paliqefetregibsmun = paliqefetregibsmun;
    }

    pub fn vtribregibsmun(&self) -> f64 {
        self.vtribregibsmun
    }

    pub fn set_vtribregibsmun(&mut self, vtribregibsmun: f64) {
        self.vtribregibsmun = vtribregibsmun;
    }

    pub fn paliqefetregcbs(&self) -> f64 {
        self.paliqefetregcbs
    }

    pub fn set_paliqefetregcbs(&mut self, paliqefetregcbs: f64) {
        self.paliqefetregcbs = paliqefetregcbs;
    }

    pub fn vtribregcbs(&self) -> f64 {
        self.vtribregcbs
    }

    pub fn set_vtribregcbs(&mut self, vtribregcbs: f64) {
        self.vtribregcbs = vtribregcbs;
    }
}

#[derive(Debug, Default)]
pub struct GTribCompraGov {
    paliqibsuf: f64,
    vtribibsuf: f64,
    paliqibsmun: f64,
    vtribibsmun: f64,
    paliqcbs: f64,
    vtribcbs: f64,
}

impl GTribCompraGov {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn paliqibsuf(&self) -> f64 {
        self.paliqibsuf
    }

    pub fn set_paliqibsuf(&mut self, paliqibsuf: f64) {
        self.paliqibsuf = paliqibsuf;
    }

    pub fn vtribibsuf(&self) -> f64 {
        self.vtribibsuf
    }

    pub fn set_vtribibsuf(&mut self, vtribibsuf: f64) {
        self.vtribibsuf = vtribibsuf;
    }

    pub fn paliqibsmun(&self) -> f64 {
        self.paliqibsmun
    }

    pub fn set_paliqibsmun(&mut self, paliqibsmun: f64) {
        self.paliqibsmun = paliqibsmun;
    }

    pub fn vtribibsmun(&self) -> f64 {
        self.vtribibsmun
    }

    pub fn set_vtribibsmun(&mut self, vtribibsmun: f64) {
        self.vtribibsmun = vtribibsmun;
    }

    pub fn paliqcbs(&self) -> f64 {
        self.paliqcbs
    }

    pub fn set_paliqcbs(&mut self, paliqcbs: f64) {
        self.paliqcbs = paliqcbs;
    }

    pub fn vtribcbs(&self) -> f64 {
        self.vtribcbs
    }

    pub fn set_vtribcbs(&mut self, vtribcbs: f64) {
        self.vtribcbs = vtribcbs;
    }
}

#[derive(Debug, Default)]
pub struct GTransfCred {
    vibs: f64,
    vcbs: f64,
}

impl GTransfCred {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vibs(&self) -> f64 {
        self.vibs
    }

    pub fn set_vibs(&mut self, vibs: f64) {
        self.vibs = vibs;
    }

    pub fn vcbs(&self) -> f64 {
        self.vcbs
    }

    pub fn set_vcbs(&mut self, vcbs: f64) {
        self.vcbs = vcbs;
    }
}

#[derive(Debug, Default)]
pub struct GAjusteCompet {
    competapur: Option<String>,
    vibs: f64,
    vcbs: f64,
}

impl GAjusteCompet {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn competapur(&self) -> Option<&str> {
        self.competapur.as_deref()
    }

    pub fn set_competapur(&mut self, competapur: Option<String>) {
        self.competapur = competapur;
    }

    pub fn vibs(&self) -> f64 {
        self.vibs
    }

    pub fn set_vibs(&mut self, vibs: f64) {
        self.vibs = vibs;
    }

    pub fn vcbs(&self) -> f64 {
        self.vcbs
    }

    pub fn set_vcbs(&mut self, vcbs: f64) {
        self.vcbs = vcbs;
    }
}

#[derive(Debug, Default)]
pub struct GEstornoCred {
    vibsestcred: f64,
    vcbsestcred: f64,
}

impl GEstornoCred {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vibsestcred(&self) -> f64 {
        self.vibsestcred
    }

    pub fn set_vibsestcred(&mut self, vibsestcred: f64) {
        self.vibsestcred = vibsestcred;
    }

    pub fn vcbsestcred(&self) -> f64 {
        self.vcbsestcred
    }

    pub fn set_vcbsestcred(&mut self, vcbsestcred: f64) {
        self.vcbsestcred = vcbsestcred;
    }
}

#[derive(Debug, Default)]
pub struct GCredPresOper {
    pub gibscredpres: GCredPres,
    pub gcbscredpres: GCredPres,
    vbccredpres: f64,
    ccredpres: String,
}

impl GCredPresOper {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vbccredpres(&self) -> f64 {
        self.vbccredpres
    }

    pub fn set_vbccredpres(&mut self, vbccredpres: f64) {
        self.vbccredpres = vbccredpres;
    }

    pub fn ccredpres(&self) -> &str {
        &self.ccredpres
    }

    pub fn set_ccredpres(&mut self, ccredpres: impl Into<String>) {
        self.ccredpres = ccredpres.into();
    }
}

#[derive(Debug, Default)]
pub struct GCredPres {
    pcredpres: f64,
    vcredpres: f64,
    vcredprescondsus: f64,
}

impl GCredPres {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn pcredpres(&self) -> f64 {
        self.pcredpres
    }

    pub fn set_pcredpres(&mut self, pcredpres: f64) {
        self.pcredpres = pcredpres;
    }

    pub fn vcredpres(&self) -> f64 {
        self.vcredpres
    }

    pub fn set_vcredpres(&mut self, vcredpres: f64) {
        self.vcredpres = vcredpres;
    }

    pub fn vcredprescondsus(&self) -> f64 {
        self.vcredprescondsus
    }

    pub fn set_vcredprescondsus(&mut self, vcredprescondsus: f64) {
        self.vcredprescondsus = vcredprescondsus;
    }
}

#[derive(Debug, Default)]
pub struct GCredPresIBSZFM {
    competapur: Option<String>,
    tpcredpresibszfm: TpCredPresIBSZFM,
    vcredpresibszfm: f64,
}

impl GCredPresIBSZFM {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn competapur(&self) -> Option<&str> {
        self.competapur.as_deref()
    }

    pub fn set_competapur(&mut self, competapur: Option<String>) {
        self.competapur = competapur;
    }

    pub fn tpcredpresibszfm(&self) -> TpCredPresIBSZFM {
        self.tpcredpresibszfm
    }

    pub fn set_tpcredpresibszfm(&mut self, tpcredpresibszfm: TpCredPresIBSZFM) {
        self.tpcredpresibszfm = tpcredpresibszfm;
    }

    pub fn vcredpresibszfm(&self) -> f64 {
        self.vcredpresibszfm
    }

    pub fn set_vcredpresibszfm(&mut self, vcredpresibszfm: f64) {
        self.vcredpresibszfm = vcredpresibszfm;
    }
}
