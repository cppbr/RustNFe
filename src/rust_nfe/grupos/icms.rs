// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::convnf::{
    CsosnICMS, CstICMS, IndDeduzDeson, ModBC, ModBCST, MotDesICMS, MotRedAdRem, Orig,
};

#[derive(Debug, Clone, Default)]
pub struct Icms {
    vicmsprevisto_informado: bool,
    // NB02
    vicmsprevisto: f64,
    inddeduzdeson: IndDeduzDeson,
    orig: Orig,
    cst: CstICMS,
    csosn: CsosnICMS,
    modbc: ModBC,
    vbc_informado: bool,
    vbc: f64,
    picms_informado: bool,
    picms: f64,
    vicms_informado: bool,
    vicms: f64,
    pfcp: f64,
    vfcp: f64,
    vbcfcp: f64,
    modbcst: ModBCST,
    pmvast: f64,
    predbcst: f64,
    vbcst: f64,
    picmsst: f64,
    vicmsst: f64,
    vbcfcpst: f64,
    pfcpst: f64,
    vfcpst: f64,
    vicmsdeson: f64,
    motdesicms: MotDesICMS,
    vicmsop_informado: bool,
    vicmsop: f64,
    pdif_informado: bool,
    pdif: f64,
    vicmsdif_informado: bool,
    vicmsdif: f64,
    icmsstret_informado: bool,
    pst_informado: bool,
    vicmssubstituto_informado: bool,
    fcpstret_informado: bool,
    icmsefet_informado: bool,
    vbcstret: f64,
    pst: f64,
    vicmssubstituto: f64,
    vicmsstret: f64,
    vbcfcpstret: f64,
    pfcpstret: f64,
    vfcpstret: f64,
    vbcstdest: f64,
    vicmsstdest: f64,
    predbcefet: f64,
    vbcefet: f64,
    picmsefet: f64,
    vicmsefet: f64,
    pbcop: f64,
    ufst: String,
    predbc_informado: bool,
    predbc: f64,
    cbenefrbc: String,
    pcredsn: f64,
    vcredicmssn: f64,
    vicmsstdeson: f64,
    motdesicmsst: MotDesICMS,
    fcpdif_informado: bool,
    vfcpefet_informado: bool,
    pfcpdif: f64,
    vfcpdif: f64,
    vfcpefet: f64,
    qbcmono_informado: bool,
    qbcmono: f64,
    adremicms_informado: bool,
    adremicms: f64,
    vicmsmono_informado: bool,
    vicmsmono: f64,
    qbcmonoreten_informado: bool,
    qbcmonoreten: f64,
    adremicmsreten: f64,
    vicmsmonoreten: f64,
    predadrem_informado: bool,
    predadrem: f64,
    motredadrem: MotRedAdRem,
    vicmsmonoop_informado: bool,
    vicmsmonoop: f64,
    vicmsmonodif_informado: bool,
    vicmsmonodif: f64,
    qbcmonoret_informado: bool,
    qbcmonoret: f64,
    adremicmsret: f64,
    vicmsmonoret: f64,
}

impl Icms {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn orig(&self) -> Orig {
        self.orig
    }

    pub fn set_orig(&mut self, orig: Orig) {
        self.orig = orig;
    }

    pub fn cst(&self) -> CstICMS {
        self.cst
    }

    pub fn set_cst(&mut self, cst: CstICMS) {
        self.cst = cst;
    }

    pub fn csosn(&self) -> CsosnICMS {
        self.csosn
    }

    pub fn set_csosn(&mut self, csosn: CsosnICMS) {
        self.csosn = csosn;
    }

    pub fn modbc(&self) -> ModBC {
        self.modbc
    }

    pub fn set_modbc(&mut self, modbc: ModBC) {
        self.modbc = modbc;
    }

    pub fn has_vbc(&self) -> bool {
        self.vbc_informado
    }

    pub fn vbc(&self) -> f64 {
        self.vbc
    }

    pub fn set_vbc(&mut self, vbc: f64) {
        self.vbc = vbc;
        self.vbc_informado = true;
    }

    pub fn has_picms(&self) -> bool {
        self.picms_informado
    }

    pub fn picms(&self) -> f64 {
        self.picms
    }

    pub fn set_picms(&mut self, picms: f64) {
        self.picms = picms;
        self.picms_informado = true;
    }

    pub fn has_vicms(&self) -> bool {
        self.vicms_informado
    }

    pub fn vicms(&self) -> f64 {
        self.vicms
    }

    pub fn set_vicms(&mut self, vicms: f64) {
        self.vicms = vicms;
        self.vicms_informado = true;
    }

    pub fn pfcp(&self) -> f64 {
        self.pfcp
    }

    pub fn set_pfcp(&mut self, pfcp: f64) {
        self.pfcp = pfcp;
    }

    pub fn vfcp(&self) -> f64 {
        self.vfcp
    }

    pub fn set_vfcp(&mut self, vfcp: f64) {
        self.vfcp = vfcp;
    }

    pub fn vbcfcp(&self) -> f64 {
        self.vbcfcp
    }

    pub fn set_vbcfcp(&mut self, vbcfcp: f64) {
        self.vbcfcp = vbcfcp;
    }

    pub fn modbcst(&self) -> ModBCST {
        self.modbcst
    }

    pub fn set_modbcst(&mut self, modbcst: ModBCST) {
        self.modbcst = modbcst;
    }

    pub fn pmvast(&self) -> f64 {
        self.pmvast
    }

    pub fn set_pmvast(&mut self, pmvast: f64) {
        self.pmvast = pmvast;
    }

    pub fn predbcst(&self) -> f64 {
        self.predbcst
    }

    pub fn set_predbcst(&mut self, predbcst: f64) {
        self.predbcst = predbcst;
    }

    pub fn vbcst(&self) -> f64 {
        self.vbcst
    }

    pub fn set_vbcst(&mut self, vbcst: f64) {
        self.vbcst = vbcst;
    }

    pub fn picmsst(&self) -> f64 {
        self.picmsst
    }

    pub fn set_picmsst(&mut self, picmsst: f64) {
        self.picmsst = picmsst;
    }

    pub fn vicmsst(&self) -> f64 {
        self.vicmsst
    }

    pub fn set_vicmsst(&mut self, vicmsst: f64) {
        self.vicmsst = vicmsst;
    }

    pub fn vbcfcpst(&self) -> f64 {
        self.vbcfcpst
    }

    pub fn set_vbcfcpst(&mut self, vbcfcpst: f64) {
        self.vbcfcpst = vbcfcpst;
    }

    pub fn pfcpst(&self) -> f64 {
        self.pfcpst
    }

    pub fn set_pfcpst(&mut self, pfcpst: f64) {
        self.pfcpst = pfcpst;
    }

    pub fn vfcpst(&self) -> f64 {
        self.vfcpst
    }

    pub fn set_vfcpst(&mut self, vfcpst: f64) {
        self.vfcpst = vfcpst;
    }

    pub fn vicmsdeson(&self) -> f64 {
        self.vicmsdeson
    }

    pub fn set_vicmsdeson(&mut self, vicmsdeson: f64) {
        self.vicmsdeson = vicmsdeson;
    }

    pub fn motdesicms(&self) -> MotDesICMS {
        self.motdesicms
    }

    pub fn set_motdesicms(&mut self, motdesicms: MotDesICMS) {
        self.motdesicms = motdesicms;
    }

    pub fn has_vicmsop(&self) -> bool {
        self.vicmsop_informado
    }

    pub fn vicmsop(&self) -> f64 {
        self.vicmsop
    }

    pub fn set_vicmsop(&mut self, vicmsop: f64) {
        self.vicmsop = vicmsop;
        self.vicmsop_informado = true;
    }

    pub fn has_pdif(&self) -> bool {
        self.pdif_informado
    }

    pub fn pdif(&self) -> f64 {
        self.pdif
    }

    pub fn set_pdif(&mut self, pdif: f64) {
        self.pdif = pdif;
        self.pdif_informado = true;
    }

    pub fn has_vicmsdif(&self) -> bool {
        self.vicmsdif_informado
    }

    pub fn vicmsdif(&self) -> f64 {
        self.vicmsdif
    }

    pub fn set_vicmsdif(&mut self, vicmsdif: f64) {
        self.vicmsdif = vicmsdif;
        self.vicmsdif_informado = true;
    }

    pub fn has_icmsstret(&self) -> bool {
        self.icmsstret_informado
    }

    pub fn has_pst(&self) -> bool {
        self.pst_informado
    }

    pub fn has_vicmssubstituto(&self) -> bool {
        self.vicmssubstituto_informado
    }

    pub fn has_fcpstret(&self) -> bool {
        self.fcpstret_informado
    }

    pub fn has_icmsefet(&self) -> bool {
        self.icmsefet_informado
    }

    pub fn vbcstret(&self) -> f64 {
        self.vbcstret
    }

    pub fn set_vbcstret(&mut self, vbcstret: f64) {
        self.icmsstret_informado = true;
        self.vbcstret = vbcstret;
    }

    pub fn pst(&self) -> f64 {
        self.pst
    }

    pub fn set_pst(&mut self, pst: f64) {
        self.pst_informado = true;
        self.pst = pst;
    }

    pub fn vicmssubstituto(&self) -> f64 {
        self.vicmssubstituto
    }

    pub fn set_vicmssubstituto(&mut self, vicmssubstituto: f64) {
        self.vicmssubstituto_informado = true;
        self.vicmssubstituto = vicmssubstituto;
    }

    pub fn vicmsstret(&self) -> f64 {
        self.vicmsstret
    }

    pub fn set_vicmsstret(&mut self, vicmsstret: f64) {
        self.icmsstret_informado = true;
        self.vicmsstret = vicmsstret;
    }

    pub fn vbcfcpstret(&self) -> f64 {
        self.vbcfcpstret
    }

    pub fn set_vbcfcpstret(&mut self, vbcfcpstret: f64) {
        self.fcpstret_informado = true;
        self.vbcfcpstret = vbcfcpstret;
    }

    pub fn pfcpstret(&self) -> f64 {
        self.pfcpstret
    }

    pub fn set_pfcpstret(&mut self, pfcpstret: f64) {
        self.fcpstret_informado = true;
        self.pfcpstret = pfcpstret;
    }

    pub fn vfcpstret(&self) -> f64 {
        self.vfcpstret
    }

    pub fn set_vfcpstret(&mut self, vfcpstret: f64) {
        self.fcpstret_informado = true;
        self.vfcpstret = vfcpstret;
    }

    pub fn vbcstdest(&self) -> f64 {
        self.vbcstdest
    }

    pub fn set_vbcstdest(&mut self, vbcstdest: f64) {
        self.vbcstdest = vbcstdest;
    }

    pub fn vicmsstdest(&self) -> f64 {
        self.vicmsstdest
    }

    pub fn set_vicmsstdest(&mut self, vicmsstdest: f64) {
        self.vicmsstdest = vicmsstdest;
    }

    pub fn predbcefet(&self) -> f64 {
        self.predbcefet
    }

    pub fn set_predbcefet(&mut self, predbcefet: f64) {
        self.icmsefet_informado = true;
        self.predbcefet = predbcefet;
    }

    pub fn vbcefet(&self) -> f64 {
        self.vbcefet
    }

    pub fn set_vbcefet(&mut self, vbcefet: f64) {
        self.icmsefet_informado = true;
        self.vbcefet = vbcefet;
    }

    pub fn picmsefet(&self) -> f64 {
        self.picmsefet
    }

    pub fn set_picmsefet(&mut self, picmsefet: f64) {
        self.icmsefet_informado = true;
        self.picmsefet = picmsefet;
    }

    pub fn vicmsefet(&self) -> f64 {
        self.vicmsefet
    }

    pub fn set_vicmsefet(&mut self, vicmsefet: f64) {
        self.icmsefet_informado = true;
        self.vicmsefet = vicmsefet;
    }

    pub fn pbcop(&self) -> f64 {
        self.pbcop
    }

    pub fn set_pbcop(&mut self, pbcop: f64) {
        self.pbcop = pbcop;
    }

    pub fn ufst(&self) -> &str {
        &self.ufst
    }

    pub fn set_ufst(&mut self, ufst: impl Into<String>) {
        self.ufst = ufst.into();
    }

    pub fn has_predbc(&self) -> bool {
        self.predbc_informado
    }

    pub fn predbc(&self) -> f64 {
        self.predbc
    }

    pub fn set_predbc(&mut self, predbc: f64) {
        self.predbc = predbc;
        self.predbc_informado = true;
    }

    pub fn cbenefrbc(&self) -> &str {
        &self.cbenefrbc
    }

    pub fn set_cbenefrbc(&mut self, cbenefrbc: impl Into<String>) {
        self.cbenefrbc = cbenefrbc.into();
    }

    pub fn pcredsn(&self) -> f64 {
        self.pcredsn
    }

    pub fn set_pcredsn(&mut self, pcredsn: f64) {
        self.pcredsn = pcredsn;
    }

    pub fn vcredicmssn(&self) -> f64 {
        self.vcredicmssn
    }

    pub fn set_vcredicmssn(&mut self, vcredicmssn: f64) {
        self.vcredicmssn = vcredicmssn;
    }

    pub fn vicmsstdeson(&self) -> f64 {
        self.vicmsstdeson
    }

    pub fn set_vicmsstdeson(&mut self, vicmsstdeson: f64) {
        self.vicmsstdeson = vicmsstdeson;
    }

    pub fn motdesicmsst(&self) -> MotDesICMS {
        self.motdesicmsst
    }

    pub fn set_motdesicmsst(&mut self, motdesicmsst: MotDesICMS) {
        self.motdesicmsst = motdesicmsst;
    }

    pub fn has_fcpdif(&self) -> bool {
        self.fcpdif_informado || self.vfcpefet_informado
    }

    pub fn has_vfcpefet(&self) -> bool {
        self.vfcpefet_informado
    }

    pub fn pfcpdif(&self) -> f64 {
        self.pfcpdif
    }

    pub fn set_pfcpdif(&mut self, pfcpdif: f64) {
        self.pfcpdif = pfcpdif;
        self.fcpdif_informado = true;
    }

    pub fn vfcpdif(&self) -> f64 {
        self.vfcpdif
    }

    pub fn set_vfcpdif(&mut self, vfcpdif: f64) {
        self.vfcpdif = vfcpdif;
        self.fcpdif_informado = true;
    }

    pub fn vfcpefet(&self) -> f64 {
        self.vfcpefet
    }

    pub fn set_vfcpefet(&mut self, vfcpefet: f64) {
        self.vfcpefet = vfcpefet;
        self.vfcpefet_informado = true;
    }

    /// Setters preservam zero explicito; clear() restaura ausencia dos opcionais.
    pub fn has_qbcmono(&self) -> bool {
        self.qbcmono_informado
    }

    pub fn qbcmono(&self) -> f64 {
        self.qbcmono
    }

    pub fn set_qbcmono(&mut self, qbcmono: f64) {
        self.qbcmono = qbcmono;
        self.qbcmono_informado = true;
    }

    pub fn has_adremicms(&self) -> bool {
        self.adremicms_informado
    }

    pub fn adremicms(&self) -> f64 {
        self.adremicms
    }

    pub fn set_adremicms(&mut self, adremicms: f64) {
        self.adremicms = adremicms;
        self.adremicms_informado = true;
    }

    pub fn has_vicmsmono(&self) -> bool {
        self.vicmsmono_informado
    }

    pub fn vicmsmono(&self) -> f64 {
        self.vicmsmono
    }

    pub fn set_vicmsmono(&mut self, vicmsmono: f64) {
        self.vicmsmono = vicmsmono;
        self.vicmsmono_informado = true;
    }

    pub fn has_qbcmonoreten(&self) -> bool {
        self.qbcmonoreten_informado
    }

    pub fn qbcmonoreten(&self) -> f64 {
        self.qbcmonoreten
    }

    pub fn set_qbcmonoreten(&mut self, qbcmonoreten: f64) {
        self.qbcmonoreten = qbcmonoreten;
        self.qbcmonoreten_informado = true;
    }

    pub fn adremicmsreten(&self) -> f64 {
        self.adremicmsreten
    }

    pub fn set_adremicmsreten(&mut self, adremicmsreten: f64) {
        self.adremicmsreten = adremicmsreten;
    }

    pub fn vicmsmonoreten(&self) -> f64 {
        self.vicmsmonoreten
    }

    pub fn set_vicmsmonoreten(&mut self, vicmsmonoreten: f64) {
        self.vicmsmonoreten = vicmsmonoreten;
    }

    pub fn has_predadrem(&self) -> bool {
        self.predadrem_informado
    }

    pub fn predadrem(&self) -> f64 {
        self.predadrem
    }

    pub fn set_predadrem(&mut self, predadrem: f64) {
        self.predadrem = predadrem;
        self.predadrem_informado = true;
    }

    pub fn motredadrem(&self) -> MotRedAdRem {
        self.motredadrem
    }

    pub fn set_motredadrem(&mut self, motredadrem: MotRedAdRem) {
        self.motredadrem = motredadrem;
    }

    pub fn has_vicmsmonoop(&self) -> bool {
        self.vicmsmonoop_informado
    }

    pub fn vicmsmonoop(&self) -> f64 {
        self.vicmsmonoop
    }

    pub fn set_vicmsmonoop(&mut self, vicmsmonoop: f64) {
        self.vicmsmonoop = vicmsmonoop;
        self.vicmsmonoop_informado = true;
    }

    pub fn has_vicmsmonodif(&self) -> bool {
        self.vicmsmonodif_informado
    }

    pub fn vicmsmonodif(&self) -> f64 {
        self.vicmsmonodif
    }

    pub fn set_vicmsmonodif(&mut self, vicmsmonodif: f64) {
        self.vicmsmonodif = vicmsmonodif;
        self.vicmsmonodif_informado = true;
    }

    pub fn has_qbcmonoret(&self) -> bool {
        self.qbcmonoret_informado
    }

    pub fn qbcmonoret(&self) -> f64 {
        self.qbcmonoret
    }

    pub fn set_qbcmonoret(&mut self, qbcmonoret: f64) {
        self.qbcmonoret = qbcmonoret;
        self.qbcmonoret_informado = true;
    }

    pub fn adremicmsret(&self) -> f64 {
        self.adremicmsret
    }

    pub fn set_adremicmsret(&mut self, adremicmsret: f64) {
        self.adremicmsret = adremicmsret;
    }

    pub fn vicmsmonoret(&self) -> f64 {
        self.vicmsmonoret
    }

    pub fn set_vicmsmonoret(&mut self, vicmsmonoret: f64) {
        self.vicmsmonoret = vicmsmonoret;
    }

    pub fn inddeduzdeson(&self) -> IndDeduzDeson {
        self.inddeduzdeson
    }

    pub fn set_inddeduzdeson(&mut self, inddeduzdeson: IndDeduzDeson) {
        self.inddeduzdeson = inddeduzdeson;
    }

    /// Grupo ICMSPrevistoPagtoAntecip (NT 2026.008), sem CST nem CSOSN. O zero informado é gerado.
    pub fn has_vicmsprevisto(&self) -> bool {
        self.vicmsprevisto_informado
    }

    pub fn vicmsprevisto(&self) -> f64 {
        self.vicmsprevisto
    }

    pub fn set_vicmsprevisto(&mut self, vicmsprevisto: f64) {
        self.vicmsprevisto_informado = true;
        self.vicmsprevisto = vicmsprevisto;
    }
}
