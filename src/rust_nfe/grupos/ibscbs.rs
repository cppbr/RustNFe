// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::GIBSCBSMono;
use crate::base::utilitario::quase_zero;
use crate::convnf::{IndDoacao, IndTransicao408, TpALCZFMCBS, TpCredPresIBSZFM};

/// gDif - Grupo de informações do diferimento
#[derive(Debug, Clone, Default)]
pub struct GDif {
    pdif: f64,
    vdif: f64,
}

impl GDif {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.pdif) && quase_zero(self.vdif)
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

/// gDevTrib - Grupo de informações da devolução de tributos
#[derive(Debug, Clone, Default)]
pub struct GDevTrib {
    pdevtrib: f64,
    vdevtrib: f64,
}

impl GDevTrib {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.pdevtrib) && quase_zero(self.vdevtrib)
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

/// gRed - Grupo de informações da redução da alíquota
#[derive(Debug, Clone, Default)]
pub struct GRed {
    predaliq: f64,
    paliqefet: f64,
}

impl GRed {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.predaliq) && quase_zero(self.paliqefet)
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

/// UB17 - gIBSUF - Grupo de informações do IBS para a UF
#[derive(Debug, Clone, Default)]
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

    pub fn is_empty(&self) -> bool {
        quase_zero(self.pibsuf)
            && quase_zero(self.vibsuf)
            && self.gdif.is_empty()
            && self.gdevtrib.is_empty()
            && self.gred.is_empty()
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

/// UB36 - gIBSMun - Grupo de informações do IBS para o município
#[derive(Debug, Clone, Default)]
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

    pub fn is_empty(&self) -> bool {
        quase_zero(self.pibsmun)
            && quase_zero(self.vibsmun)
            && self.gdif.is_empty()
            && self.gdevtrib.is_empty()
            && self.gred.is_empty()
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

/// UB66a - gALCZFMCBS - Operações em áreas incentivadas (ALC/ZFM) - CBS alíquota zero
#[derive(Debug, Clone, Default)]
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

    pub fn is_empty(&self) -> bool {
        self.tpalczfmcbs == TpALCZFMCBS::None
            && self.nprocsuframa.is_empty()
            && quase_zero(self.paliqefetregcbs)
            && quase_zero(self.vtribregcbs)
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

/// UB55 - gCBS - Grupo de informações da CBS
#[derive(Debug, Clone, Default)]
pub struct GCBS {
    pub gdif: GDif,
    pub gdevtrib: GDevTrib,
    pub gred: GRed,
    pub galczfmcbs: GALCZFMCBS,
    pcbs: f64,
    vcbs: f64,
    // UB56a
    indtransicao408: IndTransicao408,
}

impl GCBS {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.indtransicao408 == IndTransicao408::None
            && quase_zero(self.pcbs)
            && quase_zero(self.vcbs)
            && self.gdif.is_empty()
            && self.gdevtrib.is_empty()
            && self.gred.is_empty()
            && self.galczfmcbs.is_empty()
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

    pub fn indtransicao408(&self) -> IndTransicao408 {
        self.indtransicao408
    }

    pub fn set_indtransicao408(&mut self, indtransicao408: IndTransicao408) {
        self.indtransicao408 = indtransicao408;
    }
}

/// UB68 - gTribRegular - Grupo de informações da tributação regular
#[derive(Debug, Clone, Default)]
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

    pub fn is_empty(&self) -> bool {
        self.cstreg.is_empty()
            && self.cclasstribreg.is_empty()
            && quase_zero(self.paliqefetregibsuf)
            && quase_zero(self.vtribregibsuf)
            && quase_zero(self.paliqefetregibsmun)
            && quase_zero(self.vtribregibsmun)
            && quase_zero(self.paliqefetregcbs)
            && quase_zero(self.vtribregcbs)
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

/// UB82a - gTribCompraGov - Tributação em compras governamentais
#[derive(Debug, Clone, Default)]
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

    pub fn is_empty(&self) -> bool {
        quase_zero(self.paliqibsuf)
            && quase_zero(self.vtribibsuf)
            && quase_zero(self.paliqibsmun)
            && quase_zero(self.vtribibsmun)
            && quase_zero(self.paliqcbs)
            && quase_zero(self.vtribcbs)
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

/// UB16a - gRedBC - Redução da base de cálculo na venda ou revenda de bens de capital (NT 2025.002 v1.60)
#[derive(Debug, Clone, Default)]
pub struct GRedBC {
    vredbcibs: f64,
    vredbccbs: f64,
}

impl GRedBC {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vredbcibs) && quase_zero(self.vredbccbs)
    }

    pub fn vredbcibs(&self) -> f64 {
        self.vredbcibs
    }

    pub fn set_vredbcibs(&mut self, vredbcibs: f64) {
        self.vredbcibs = vredbcibs;
    }

    pub fn vredbccbs(&self) -> f64 {
        self.vredbccbs
    }

    pub fn set_vredbccbs(&mut self, vredbccbs: f64) {
        self.vredbccbs = vredbccbs;
    }
}

/// UB15 - gIBSCBS - Grupo de informações do IBS e da CBS
/// O grupo é gerado quando vBC é informado, inclusive com zero: o CST com ind_gIBSCBS=1 exige o
/// grupo (RV UB13-30) mesmo sem valores, como na nota complementar sem valor de produto.
#[derive(Debug, Clone, Default)]
pub struct GIBSCBS {
    pub gredbc: GRedBC,
    pub gibsuf: GIBSUF,
    pub gibsmun: GIBSMun,
    pub gcbs: GCBS,
    pub gtribregular: GTribRegular,
    pub gtribcompragov: GTribCompraGov,
    vbc: f64,
    vibs: f64,
    informado: bool,
}

impl GIBSCBS {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        !self.informado
            && self.gredbc.is_empty()
            && quase_zero(self.vbc)
            && quase_zero(self.vibs)
            && self.gibsuf.is_empty()
            && self.gibsmun.is_empty()
            && self.gcbs.is_empty()
            && self.gtribregular.is_empty()
            && self.gtribcompragov.is_empty()
    }

    pub fn vbc(&self) -> f64 {
        self.vbc
    }

    pub fn set_vbc(&mut self, vbc: f64) {
        self.vbc = vbc;
        self.informado = true;
    }

    pub fn vibs(&self) -> f64 {
        self.vibs
    }

    pub fn set_vibs(&mut self, vibs: f64) {
        self.vibs = vibs;
    }
}

/// UB106 - gTransfCred - Transferências de crédito
#[derive(Debug, Clone, Default)]
pub struct GTransfCred {
    // UB106a
    competapur: Option<String>,
    vibs: f64,
    vcbs: f64,
}

impl GTransfCred {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        !self.competapur.is_some() && quase_zero(self.vibs) && quase_zero(self.vcbs)
    }

    pub fn competapur(&self) -> Option<&str> {
        self.competapur.as_deref()
    }

    /// obrigatório no grupo; gerado como AAAA-MM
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

/// UB112 - gAjusteCompet - Ajuste de competência
#[derive(Debug, Clone, Default)]
pub struct GAjusteCompet {
    competapur: Option<String>,
    vibs: f64,
    vcbs: f64,
}

impl GAjusteCompet {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        !self.competapur.is_some() && quase_zero(self.vibs) && quase_zero(self.vcbs)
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

/// Nos grupos do Simples Nacional o zero é um valor válido (ex.: pIBSSN em compra da União),
/// por isso o grupo é informado quando algum campo recebe valor, inclusive zero.
/// UB115b - gIBSSN - Composição do valor do IBS para o Simples Nacional
#[derive(Debug, Clone, Default)]
pub struct GIBSSN {
    pibssn: f64,
    vibssn: f64,
    informado: bool,
}

impl GIBSSN {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        !self.informado
    }

    pub fn pibssn(&self) -> f64 {
        self.pibssn
    }

    pub fn set_pibssn(&mut self, pibssn: f64) {
        self.pibssn = pibssn;
        self.informado = true;
    }

    pub fn vibssn(&self) -> f64 {
        self.vibssn
    }

    pub fn set_vibssn(&mut self, vibssn: f64) {
        self.vibssn = vibssn;
        self.informado = true;
    }
}

/// UB115e - gCBSSN - Composição do valor da CBS para o Simples Nacional
#[derive(Debug, Clone, Default)]
pub struct GCBSSN {
    pcbssn: f64,
    vcbssn: f64,
    informado: bool,
}

impl GCBSSN {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        !self.informado
    }

    pub fn pcbssn(&self) -> f64 {
        self.pcbssn
    }

    pub fn set_pcbssn(&mut self, pcbssn: f64) {
        self.pcbssn = pcbssn;
        self.informado = true;
    }

    pub fn vcbssn(&self) -> f64 {
        self.vcbssn
    }

    pub fn set_vcbssn(&mut self, vcbssn: f64) {
        self.vcbssn = vcbssn;
        self.informado = true;
    }
}

/// UB115a - gTribSN - Composição do valor do IBS e da CBS para o Simples Nacional
/// gIBSSN é opcional; gCBSSN é gerado sempre que gTribSN for informado.
#[derive(Debug, Clone, Default)]
pub struct GTribSN {
    pub gibssn: GIBSSN,
    pub gcbssn: GCBSSN,
}

impl GTribSN {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.gibssn.is_empty() && self.gcbssn.is_empty()
    }
}

/// UB116 - gEstornoCred - Estorno de crédito
#[derive(Debug, Clone, Default)]
pub struct GEstornoCred {
    vibsestcred: f64,
    vcbsestcred: f64,
    // UB118a
    dperda: Option<String>,
}

impl GEstornoCred {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        !self.dperda.is_some() && quase_zero(self.vibsestcred) && quase_zero(self.vcbsestcred)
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

    pub fn dperda(&self) -> Option<&str> {
        self.dperda.as_deref()
    }

    pub fn set_dperda(&mut self, dperda: Option<String>) {
        self.dperda = dperda;
    }
}

/// gIBSCredPres / gCBSCredPres - Crédito presumido. Informar vCredPres ou vCredPresCondSus
#[derive(Debug, Clone, Default)]
pub struct GCredPres {
    pcredpres: f64,
    vcredpres: f64,
    vcredprescondsus: f64,
}

impl GCredPres {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.pcredpres)
            && quase_zero(self.vcredpres)
            && quase_zero(self.vcredprescondsus)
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

/// UB120 - gCredPresOper - Crédito presumido da operação
#[derive(Debug, Clone, Default)]
pub struct GCredPresOper {
    pub gibscredpres: GCredPres,
    pub gcbscredpres: GCredPres,
    vbccredpres: f64,
    ccredpres: String,
    // UB122a
    xdecpag: String,
}

impl GCredPresOper {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vbccredpres)
            && self.ccredpres.is_empty()
            && self.xdecpag.is_empty()
            && self.gibscredpres.is_empty()
            && self.gcbscredpres.is_empty()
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

    pub fn xdecpag(&self) -> &str {
        &self.xdecpag
    }

    /// usar textoDeclaracaoPagamento()
    pub fn set_xdecpag(&mut self, xdecpag: impl Into<String>) {
        self.xdecpag = xdecpag.into();
    }

    /// literal exigido pela NT e pelo XSD
    pub fn texto_declaracao_pagamento(&mut self) -> String {
        "Declaro, para fins de apropriação do crédito presumido solicitado, relativo à operação registrada no documento fiscal eletrônico: I - já ter efetuado o pagamento integral do valor da operação ao fornecedor, nos termos do art. 126, § 5º, II, da Lei Complementar nº 214, de 16 de janeiro de 2025; II - estar ciente de que a prestação de declaração falsa sujeita-me às penalidades administrativas e sanções penais previstas na legislação, sem prejuízo do estorno do crédito indevidamente apropriado com os acréscimos legais.".to_string()
    }
}

/// UB131 - gCredPresIBSZFM - Crédito presumido do IBS na ZFM
#[derive(Debug, Clone, Default)]
pub struct GCredPresIBSZFM {
    competapur: Option<String>,
    tpcredpresibszfm: TpCredPresIBSZFM,
    vcredpresibszfm: f64,
}

impl GCredPresIBSZFM {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        !self.competapur.is_some()
            && self.tpcredpresibszfm == TpCredPresIBSZFM::None
            && quase_zero(self.vcredpresibszfm)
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

/// UB12 - IBSCBS - Informações do IBS e da CBS
#[derive(Debug, Clone, Default)]
pub struct IbsCbs {
    pub gibscbs: GIBSCBS,
    pub gibscbsmono: GIBSCBSMono,
    pub gtransfcred: GTransfCred,
    pub gajustecompet: GAjusteCompet,
    pub gtribsn: GTribSN,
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

    pub fn is_empty(&self) -> bool {
        self.cst.is_empty()
            && self.cclasstrib.is_empty()
            && self.inddoacao == IndDoacao::None
            && self.gibscbs.is_empty()
            && self.gibscbsmono.is_empty()
            && self.gtransfcred.is_empty()
            && self.gajustecompet.is_empty()
            && self.gtribsn.is_empty()
            && self.gestornocred.is_empty()
            && self.gcredpresoper.is_empty()
            && self.gcredpresibszfm.is_empty()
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
