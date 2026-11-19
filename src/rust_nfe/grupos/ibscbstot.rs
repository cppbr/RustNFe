// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Default)]
pub struct IsTot {
    vis: f64,
}

impl IsTot {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vis(&self) -> f64 {
        self.vis
    }

    pub fn set_vis(&mut self, vis: f64) {
        self.vis = vis;
    }
}

#[derive(Debug, Default)]
pub struct IbsCbsTot {
    pub gibs: GIBSTot,
    pub gcbs: GCBSTot,
    pub gmono: GMonoTot,
    pub gestornocred: GEstornoCredTot,
    vbcibscbs: f64,
}

impl IbsCbsTot {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vbcibscbs(&self) -> f64 {
        self.vbcibscbs
    }

    pub fn set_vbcibscbs(&mut self, vbcibscbs: f64) {
        self.vbcibscbs = vbcibscbs;
    }
}

#[derive(Debug, Default)]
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

#[derive(Debug, Default)]
pub struct GIBSUFTot {
    vdif: f64,
    vdevtrib: f64,
    vibsuf: f64,
}

impl GIBSUFTot {
    pub fn clear(&mut self) {
        *self = Self::default();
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

#[derive(Debug, Default)]
pub struct GIBSMunTot {
    vdif: f64,
    vdevtrib: f64,
    vibsmun: f64,
}

impl GIBSMunTot {
    pub fn clear(&mut self) {
        *self = Self::default();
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

#[derive(Debug, Default)]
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

#[derive(Debug, Default)]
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

#[derive(Debug, Default)]
pub struct GEstornoCredTot {
    vibsestcred: f64,
    vcbsestcred: f64,
}

impl GEstornoCredTot {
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
