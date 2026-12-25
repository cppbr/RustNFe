// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::base::utilitario::quase_zero;

/// W31 - ISTot - Grupo total do Imposto Seletivo
#[derive(Debug, Clone, Default)]
pub struct IsTot {
    vis: f64,
}

impl IsTot {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vis)
    }

    pub fn vis(&self) -> f64 {
        self.vis
    }

    pub fn set_vis(&mut self, vis: f64) {
        self.vis = vis;
    }
}

/// W37 - gIBSUF - Grupo total do IBS da UF
#[derive(Debug, Clone, Default)]
pub struct GIBSUFTot {
    vdif: f64,
    vdevtrib: f64,
    vibsuf: f64,
}

impl GIBSUFTot {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vdif) && quase_zero(self.vdevtrib) && quase_zero(self.vibsuf)
    }

    pub fn vdif(&self) -> f64 {
        self.vdif
    }

    pub fn set_vdif(&mut self, vdif: f64) {
        self.vdif = vdif;
    }

    pub fn vdevtrib(&self) -> f64 {
        self.vdevtrib
    }

    pub fn set_vdevtrib(&mut self, vdevtrib: f64) {
        self.vdevtrib = vdevtrib;
    }

    pub fn vibsuf(&self) -> f64 {
        self.vibsuf
    }

    pub fn set_vibsuf(&mut self, vibsuf: f64) {
        self.vibsuf = vibsuf;
    }
}

/// W42 - gIBSMun - Grupo total do IBS do município
#[derive(Debug, Clone, Default)]
pub struct GIBSMunTot {
    vdif: f64,
    vdevtrib: f64,
    vibsmun: f64,
}

impl GIBSMunTot {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vdif) && quase_zero(self.vdevtrib) && quase_zero(self.vibsmun)
    }

    pub fn vdif(&self) -> f64 {
        self.vdif
    }

    pub fn set_vdif(&mut self, vdif: f64) {
        self.vdif = vdif;
    }

    pub fn vdevtrib(&self) -> f64 {
        self.vdevtrib
    }

    pub fn set_vdevtrib(&mut self, vdevtrib: f64) {
        self.vdevtrib = vdevtrib;
    }

    pub fn vibsmun(&self) -> f64 {
        self.vibsmun
    }

    pub fn set_vibsmun(&mut self, vibsmun: f64) {
        self.vibsmun = vibsmun;
    }
}

/// W36 - gIBS - Grupo total do IBS
#[derive(Debug, Clone, Default)]
pub struct GIBSTot {
    pub gibsuf: GIBSUFTot,
    pub gibsmun: GIBSMunTot,
    vibs: f64,
    vcredpres: f64,
    vcredprescondsus: f64,
}

impl GIBSTot {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vibs)
            && quase_zero(self.vcredpres)
            && quase_zero(self.vcredprescondsus)
            && self.gibsuf.is_empty()
            && self.gibsmun.is_empty()
    }

    pub fn vibs(&self) -> f64 {
        self.vibs
    }

    pub fn set_vibs(&mut self, vibs: f64) {
        self.vibs = vibs;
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

/// W50 - gCBS - Grupo total da CBS
#[derive(Debug, Clone, Default)]
pub struct GCBSTot {
    vdif: f64,
    vdevtrib: f64,
    vcbs: f64,
    vcredpres: f64,
    vcredprescondsus: f64,
}

impl GCBSTot {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vdif)
            && quase_zero(self.vdevtrib)
            && quase_zero(self.vcbs)
            && quase_zero(self.vcredpres)
            && quase_zero(self.vcredprescondsus)
    }

    pub fn vdif(&self) -> f64 {
        self.vdif
    }

    pub fn set_vdif(&mut self, vdif: f64) {
        self.vdif = vdif;
    }

    pub fn vdevtrib(&self) -> f64 {
        self.vdevtrib
    }

    pub fn set_vdevtrib(&mut self, vdevtrib: f64) {
        self.vdevtrib = vdevtrib;
    }

    pub fn vcbs(&self) -> f64 {
        self.vcbs
    }

    pub fn set_vcbs(&mut self, vcbs: f64) {
        self.vcbs = vcbs;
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

/// W57 - gMono - Grupo total da monofasia
#[derive(Debug, Clone, Default)]
pub struct GMonoTot {
    vibsmono: f64,
    vcbsmono: f64,
    vibsmonoreten: f64,
    vcbsmonoreten: f64,
    vibsmonoret: f64,
    vcbsmonoret: f64,
}

impl GMonoTot {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vibsmono)
            && quase_zero(self.vcbsmono)
            && quase_zero(self.vibsmonoreten)
            && quase_zero(self.vcbsmonoreten)
            && quase_zero(self.vibsmonoret)
            && quase_zero(self.vcbsmonoret)
    }

    pub fn vibsmono(&self) -> f64 {
        self.vibsmono
    }

    pub fn set_vibsmono(&mut self, vibsmono: f64) {
        self.vibsmono = vibsmono;
    }

    pub fn vcbsmono(&self) -> f64 {
        self.vcbsmono
    }

    pub fn set_vcbsmono(&mut self, vcbsmono: f64) {
        self.vcbsmono = vcbsmono;
    }

    pub fn vibsmonoreten(&self) -> f64 {
        self.vibsmonoreten
    }

    pub fn set_vibsmonoreten(&mut self, vibsmonoreten: f64) {
        self.vibsmonoreten = vibsmonoreten;
    }

    pub fn vcbsmonoreten(&self) -> f64 {
        self.vcbsmonoreten
    }

    pub fn set_vcbsmonoreten(&mut self, vcbsmonoreten: f64) {
        self.vcbsmonoreten = vcbsmonoreten;
    }

    pub fn vibsmonoret(&self) -> f64 {
        self.vibsmonoret
    }

    pub fn set_vibsmonoret(&mut self, vibsmonoret: f64) {
        self.vibsmonoret = vibsmonoret;
    }

    pub fn vcbsmonoret(&self) -> f64 {
        self.vcbsmonoret
    }

    pub fn set_vcbsmonoret(&mut self, vcbsmonoret: f64) {
        self.vcbsmonoret = vcbsmonoret;
    }
}

/// W59e - gEstornoCred - Grupo total do estorno de crédito
#[derive(Debug, Clone, Default)]
pub struct GEstornoCredTot {
    vibsestcred: f64,
    vcbsestcred: f64,
}

impl GEstornoCredTot {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vibsestcred) && quase_zero(self.vcbsestcred)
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

/// W59h - gTribSN - Totais da composição do IBS e da CBS para o Simples Nacional
#[derive(Debug, Clone, Default)]
pub struct GTribSNTot {
    vibssn: f64,
    vcbssn: f64,
}

impl GTribSNTot {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vibssn) && quase_zero(self.vcbssn)
    }

    pub fn vibssn(&self) -> f64 {
        self.vibssn
    }

    pub fn set_vibssn(&mut self, vibssn: f64) {
        self.vibssn = vibssn;
    }

    pub fn vcbssn(&self) -> f64 {
        self.vcbssn
    }

    pub fn set_vcbssn(&mut self, vcbssn: f64) {
        self.vcbssn = vcbssn;
    }
}

/// W34 - IBSCBSTot - Totais da NF-e com IBS e CBS
#[derive(Debug, Clone, Default)]
pub struct IbsCbsTot {
    pub gibs: GIBSTot,
    pub gcbs: GCBSTot,
    pub gmono: GMonoTot,
    pub gestornocred: GEstornoCredTot,
    pub gtribsn: GTribSNTot,
    vbcibscbs: f64,
}

impl IbsCbsTot {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        quase_zero(self.vbcibscbs)
            && self.gibs.is_empty()
            && self.gcbs.is_empty()
            && self.gmono.is_empty()
            && self.gestornocred.is_empty()
            && self.gtribsn.is_empty()
    }

    pub fn vbcibscbs(&self) -> f64 {
        self.vbcibscbs
    }

    pub fn set_vbcibscbs(&mut self, vbcibscbs: f64) {
        self.vbcibscbs = vbcibscbs;
    }
}
