// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::base::utilitario::quase_zero;

/// gMonoPadrao de gIBSMonoAdRem
#[derive(Debug, Clone, Default)]
pub struct GIBSMonoPadraoAdRem {
    qbcmono: f64,
    adremibs: f64,
    vibsmono: f64,
}

impl GIBSMonoPadraoAdRem {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.qbcmono) && quase_zero(self.adremibs) && quase_zero(self.vibsmono)
    }

    pub fn qbcmono(&self) -> f64 {
        self.qbcmono
    }

    pub fn set_qbcmono(&mut self, qbcmono: f64) {
        self.qbcmono = qbcmono;
    }

    pub fn adremibs(&self) -> f64 {
        self.adremibs
    }

    pub fn set_adremibs(&mut self, adremibs: f64) {
        self.adremibs = adremibs;
    }

    pub fn vibsmono(&self) -> f64 {
        self.vibsmono
    }

    pub fn set_vibsmono(&mut self, vibsmono: f64) {
        self.vibsmono = vibsmono;
    }
}

/// gMonoReten de gIBSMonoAdRem
#[derive(Debug, Clone, Default)]
pub struct GIBSMonoRetenAdRem {
    qbcmonoreten: f64,
    adremibsreten: f64,
    vibsmonoreten: f64,
}

impl GIBSMonoRetenAdRem {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.qbcmonoreten)
            && quase_zero(self.adremibsreten)
            && quase_zero(self.vibsmonoreten)
    }

    pub fn qbcmonoreten(&self) -> f64 {
        self.qbcmonoreten
    }

    pub fn set_qbcmonoreten(&mut self, qbcmonoreten: f64) {
        self.qbcmonoreten = qbcmonoreten;
    }

    pub fn adremibsreten(&self) -> f64 {
        self.adremibsreten
    }

    pub fn set_adremibsreten(&mut self, adremibsreten: f64) {
        self.adremibsreten = adremibsreten;
    }

    pub fn vibsmonoreten(&self) -> f64 {
        self.vibsmonoreten
    }

    pub fn set_vibsmonoreten(&mut self, vibsmonoreten: f64) {
        self.vibsmonoreten = vibsmonoreten;
    }
}

/// gMonoPadrao de gIBSMonoAdValorem
#[derive(Debug, Clone, Default)]
pub struct GIBSMonoPadraoAdValorem {
    vbcmono: f64,
    paliqmonouf: f64,
    vibsmonouf: f64,
    paliqmonomun: f64,
    vibsmonomun: f64,
    vibsmono: f64,
}

impl GIBSMonoPadraoAdValorem {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vbcmono)
            && quase_zero(self.paliqmonouf)
            && quase_zero(self.vibsmonouf)
            && quase_zero(self.paliqmonomun)
            && quase_zero(self.vibsmonomun)
            && quase_zero(self.vibsmono)
    }

    pub fn vbcmono(&self) -> f64 {
        self.vbcmono
    }

    pub fn set_vbcmono(&mut self, vbcmono: f64) {
        self.vbcmono = vbcmono;
    }

    pub fn paliqmonouf(&self) -> f64 {
        self.paliqmonouf
    }

    pub fn set_paliqmonouf(&mut self, paliqmonouf: f64) {
        self.paliqmonouf = paliqmonouf;
    }

    pub fn vibsmonouf(&self) -> f64 {
        self.vibsmonouf
    }

    pub fn set_vibsmonouf(&mut self, vibsmonouf: f64) {
        self.vibsmonouf = vibsmonouf;
    }

    pub fn paliqmonomun(&self) -> f64 {
        self.paliqmonomun
    }

    pub fn set_paliqmonomun(&mut self, paliqmonomun: f64) {
        self.paliqmonomun = paliqmonomun;
    }

    pub fn vibsmonomun(&self) -> f64 {
        self.vibsmonomun
    }

    pub fn set_vibsmonomun(&mut self, vibsmonomun: f64) {
        self.vibsmonomun = vibsmonomun;
    }

    pub fn vibsmono(&self) -> f64 {
        self.vibsmono
    }

    pub fn set_vibsmono(&mut self, vibsmono: f64) {
        self.vibsmono = vibsmono;
    }
}

/// gMonoReten de gIBSMonoAdValorem
#[derive(Debug, Clone, Default)]
pub struct GIBSMonoRetenAdValorem {
    vbcmonoreten: f64,
    paliqmonoreten: f64,
    vibsmonoreten: f64,
}

impl GIBSMonoRetenAdValorem {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vbcmonoreten)
            && quase_zero(self.paliqmonoreten)
            && quase_zero(self.vibsmonoreten)
    }

    pub fn vbcmonoreten(&self) -> f64 {
        self.vbcmonoreten
    }

    pub fn set_vbcmonoreten(&mut self, vbcmonoreten: f64) {
        self.vbcmonoreten = vbcmonoreten;
    }

    pub fn paliqmonoreten(&self) -> f64 {
        self.paliqmonoreten
    }

    pub fn set_paliqmonoreten(&mut self, paliqmonoreten: f64) {
        self.paliqmonoreten = paliqmonoreten;
    }

    pub fn vibsmonoreten(&self) -> f64 {
        self.vibsmonoreten
    }

    pub fn set_vibsmonoreten(&mut self, vibsmonoreten: f64) {
        self.vibsmonoreten = vibsmonoreten;
    }
}

/// gMonoRet - IBS monofásico retido anteriormente
#[derive(Debug, Clone, Default)]
pub struct GIBSMonoRet {
    vibsmonoret: f64,
}

impl GIBSMonoRet {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vibsmonoret)
    }

    pub fn vibsmonoret(&self) -> f64 {
        self.vibsmonoret
    }

    pub fn set_vibsmonoret(&mut self, vibsmonoret: f64) {
        self.vibsmonoret = vibsmonoret;
    }
}

/// gpBioDiferenca - diferença do IBS no biocombustível
#[derive(Debug, Clone, Default)]
pub struct GIBSpBioDiferenca {
    qbcbiocomb: f64,
    vibsdiferenca: f64,
}

impl GIBSpBioDiferenca {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.qbcbiocomb) && quase_zero(self.vibsdiferenca)
    }

    pub fn qbcbiocomb(&self) -> f64 {
        self.qbcbiocomb
    }

    pub fn set_qbcbiocomb(&mut self, qbcbiocomb: f64) {
        self.qbcbiocomb = qbcbiocomb;
    }

    pub fn vibsdiferenca(&self) -> f64 {
        self.vibsdiferenca
    }

    pub fn set_vibsdiferenca(&mut self, vibsdiferenca: f64) {
        self.vibsdiferenca = vibsdiferenca;
    }
}

/// gIBSMonoAdRem
#[derive(Debug, Clone, Default)]
pub struct GIBSMonoAdRem {
    pub gmonopadrao: GIBSMonoPadraoAdRem,
    pub gmonoreten: GIBSMonoRetenAdRem,
    pub gmonoret: GIBSMonoRet,
    pub gpbiodiferenca: GIBSpBioDiferenca,
}

impl GIBSMonoAdRem {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.gmonopadrao.is_empty()
            && self.gmonoreten.is_empty()
            && self.gmonoret.is_empty()
            && self.gpbiodiferenca.is_empty()
    }
}

/// gIBSMonoAdValorem
#[derive(Debug, Clone, Default)]
pub struct GIBSMonoAdValorem {
    pub gmonopadrao: GIBSMonoPadraoAdValorem,
    pub gmonoreten: GIBSMonoRetenAdValorem,
    pub gmonoret: GIBSMonoRet,
    pub gpbiodiferenca: GIBSpBioDiferenca,
}

impl GIBSMonoAdValorem {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.gmonopadrao.is_empty()
            && self.gmonoreten.is_empty()
            && self.gmonoret.is_empty()
            && self.gpbiodiferenca.is_empty()
    }
}

/// gMonoPadrao de gCBSMonoAdRem
#[derive(Debug, Clone, Default)]
pub struct GCBSMonoPadraoAdRem {
    qbcmono: f64,
    adremcbs: f64,
    vcbsmono: f64,
}

impl GCBSMonoPadraoAdRem {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.qbcmono) && quase_zero(self.adremcbs) && quase_zero(self.vcbsmono)
    }

    pub fn qbcmono(&self) -> f64 {
        self.qbcmono
    }

    pub fn set_qbcmono(&mut self, qbcmono: f64) {
        self.qbcmono = qbcmono;
    }

    pub fn adremcbs(&self) -> f64 {
        self.adremcbs
    }

    pub fn set_adremcbs(&mut self, adremcbs: f64) {
        self.adremcbs = adremcbs;
    }

    pub fn vcbsmono(&self) -> f64 {
        self.vcbsmono
    }

    pub fn set_vcbsmono(&mut self, vcbsmono: f64) {
        self.vcbsmono = vcbsmono;
    }
}

/// gMonoReten de gCBSMonoAdRem
#[derive(Debug, Clone, Default)]
pub struct GCBSMonoRetenAdRem {
    qbcmonoreten: f64,
    adremcbsreten: f64,
    vcbsmonoreten: f64,
}

impl GCBSMonoRetenAdRem {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.qbcmonoreten)
            && quase_zero(self.adremcbsreten)
            && quase_zero(self.vcbsmonoreten)
    }

    pub fn qbcmonoreten(&self) -> f64 {
        self.qbcmonoreten
    }

    pub fn set_qbcmonoreten(&mut self, qbcmonoreten: f64) {
        self.qbcmonoreten = qbcmonoreten;
    }

    pub fn adremcbsreten(&self) -> f64 {
        self.adremcbsreten
    }

    pub fn set_adremcbsreten(&mut self, adremcbsreten: f64) {
        self.adremcbsreten = adremcbsreten;
    }

    pub fn vcbsmonoreten(&self) -> f64 {
        self.vcbsmonoreten
    }

    pub fn set_vcbsmonoreten(&mut self, vcbsmonoreten: f64) {
        self.vcbsmonoreten = vcbsmonoreten;
    }
}

/// gMonoPadrao de gCBSMonoAdValorem
#[derive(Debug, Clone, Default)]
pub struct GCBSMonoPadraoAdValorem {
    vbcmono: f64,
    paliqmonocbs: f64,
    vcbsmono: f64,
}

impl GCBSMonoPadraoAdValorem {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vbcmono) && quase_zero(self.paliqmonocbs) && quase_zero(self.vcbsmono)
    }

    pub fn vbcmono(&self) -> f64 {
        self.vbcmono
    }

    pub fn set_vbcmono(&mut self, vbcmono: f64) {
        self.vbcmono = vbcmono;
    }

    pub fn paliqmonocbs(&self) -> f64 {
        self.paliqmonocbs
    }

    pub fn set_paliqmonocbs(&mut self, paliqmonocbs: f64) {
        self.paliqmonocbs = paliqmonocbs;
    }

    pub fn vcbsmono(&self) -> f64 {
        self.vcbsmono
    }

    pub fn set_vcbsmono(&mut self, vcbsmono: f64) {
        self.vcbsmono = vcbsmono;
    }
}

/// gMonoReten de gCBSMonoAdValorem
#[derive(Debug, Clone, Default)]
pub struct GCBSMonoRetenAdValorem {
    vbcmonoreten: f64,
    paliqmonoreten: f64,
    vcbsmonoreten: f64,
}

impl GCBSMonoRetenAdValorem {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vbcmonoreten)
            && quase_zero(self.paliqmonoreten)
            && quase_zero(self.vcbsmonoreten)
    }

    pub fn vbcmonoreten(&self) -> f64 {
        self.vbcmonoreten
    }

    pub fn set_vbcmonoreten(&mut self, vbcmonoreten: f64) {
        self.vbcmonoreten = vbcmonoreten;
    }

    pub fn paliqmonoreten(&self) -> f64 {
        self.paliqmonoreten
    }

    pub fn set_paliqmonoreten(&mut self, paliqmonoreten: f64) {
        self.paliqmonoreten = paliqmonoreten;
    }

    pub fn vcbsmonoreten(&self) -> f64 {
        self.vcbsmonoreten
    }

    pub fn set_vcbsmonoreten(&mut self, vcbsmonoreten: f64) {
        self.vcbsmonoreten = vcbsmonoreten;
    }
}

/// gMonoRet - CBS monofásico retido anteriormente
#[derive(Debug, Clone, Default)]
pub struct GCBSMonoRet {
    vcbsmonoret: f64,
}

impl GCBSMonoRet {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vcbsmonoret)
    }

    pub fn vcbsmonoret(&self) -> f64 {
        self.vcbsmonoret
    }

    pub fn set_vcbsmonoret(&mut self, vcbsmonoret: f64) {
        self.vcbsmonoret = vcbsmonoret;
    }
}

/// gpBioDiferenca - diferença do CBS no biocombustível
#[derive(Debug, Clone, Default)]
pub struct GCBSpBioDiferenca {
    qbcbiocomb: f64,
    vcbsdiferenca: f64,
}

impl GCBSpBioDiferenca {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.qbcbiocomb) && quase_zero(self.vcbsdiferenca)
    }

    pub fn qbcbiocomb(&self) -> f64 {
        self.qbcbiocomb
    }

    pub fn set_qbcbiocomb(&mut self, qbcbiocomb: f64) {
        self.qbcbiocomb = qbcbiocomb;
    }

    pub fn vcbsdiferenca(&self) -> f64 {
        self.vcbsdiferenca
    }

    pub fn set_vcbsdiferenca(&mut self, vcbsdiferenca: f64) {
        self.vcbsdiferenca = vcbsdiferenca;
    }
}

/// gCBSMonoAdRem
#[derive(Debug, Clone, Default)]
pub struct GCBSMonoAdRem {
    pub gmonopadrao: GCBSMonoPadraoAdRem,
    pub gmonoreten: GCBSMonoRetenAdRem,
    pub gmonoret: GCBSMonoRet,
    pub gpbiodiferenca: GCBSpBioDiferenca,
}

impl GCBSMonoAdRem {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.gmonopadrao.is_empty()
            && self.gmonoreten.is_empty()
            && self.gmonoret.is_empty()
            && self.gpbiodiferenca.is_empty()
    }
}

/// gCBSMonoAdValorem
#[derive(Debug, Clone, Default)]
pub struct GCBSMonoAdValorem {
    pub gmonopadrao: GCBSMonoPadraoAdValorem,
    pub gmonoreten: GCBSMonoRetenAdValorem,
    pub gmonoret: GCBSMonoRet,
    pub gpbiodiferenca: GCBSpBioDiferenca,
}

impl GCBSMonoAdValorem {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.gmonopadrao.is_empty()
            && self.gmonoreten.is_empty()
            && self.gmonoret.is_empty()
            && self.gpbiodiferenca.is_empty()
    }
}

/// UB84 - gIBSCBSMono - Informações do IBS e CBS em operações com imposto monofásico
#[derive(Debug, Clone, Default)]
pub struct GIBSCBSMono {
    pub gibsmonoadrem: GIBSMonoAdRem,
    pub gibsmonoadvalorem: GIBSMonoAdValorem,
    pub gcbsmonoadrem: GCBSMonoAdRem,
    pub gcbsmonoadvalorem: GCBSMonoAdValorem,
    vtotibsmonoitem: f64,
    vtotcbsmonoitem: f64,
}

impl GIBSCBSMono {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vtotibsmonoitem)
            && quase_zero(self.vtotcbsmonoitem)
            && self.gibsmonoadrem.is_empty()
            && self.gibsmonoadvalorem.is_empty()
            && self.gcbsmonoadrem.is_empty()
            && self.gcbsmonoadvalorem.is_empty()
    }

    pub fn vtotibsmonoitem(&self) -> f64 {
        self.vtotibsmonoitem
    }

    pub fn set_vtotibsmonoitem(&mut self, vtotibsmonoitem: f64) {
        self.vtotibsmonoitem = vtotibsmonoitem;
    }

    pub fn vtotcbsmonoitem(&self) -> f64 {
        self.vtotcbsmonoitem
    }

    pub fn set_vtotcbsmonoitem(&mut self, vtotcbsmonoitem: f64) {
        self.vtotcbsmonoitem = vtotcbsmonoitem;
    }
}
