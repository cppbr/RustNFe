// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::{EnderEmit, GContranotaPR, GIdentificacaoAdicional};
use crate::convnf::{Crt, TpRegimeIBSCBS};

#[derive(Debug, Clone, Default)]
pub struct Emit {
    pub enderemit: EnderEmit,
    // C23
    pub gidentificacaoadicional: GIdentificacaoAdicional,
    // C26
    pub gcontranotapr: GContranotaPR,
    cnpj: String,
    cpf: String,
    xnome: String,
    xfant: String,
    ie: String,
    iest: String,
    im: String,
    cnae: String,
    crt: Crt,
    // C21a
    tpregimeibscbs: TpRegimeIBSCBS,
    // C22
    isufemit: String,
}

impl Emit {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn cnpj(&self) -> &str {
        &self.cnpj
    }

    pub fn set_cnpj(&mut self, cnpj: impl Into<String>) {
        self.cnpj = cnpj.into();
    }

    pub fn cpf(&self) -> &str {
        &self.cpf
    }

    pub fn set_cpf(&mut self, cpf: impl Into<String>) {
        self.cpf = cpf.into();
    }

    pub fn xnome(&self) -> &str {
        &self.xnome
    }

    pub fn set_xnome(&mut self, xnome: impl Into<String>) {
        self.xnome = xnome.into();
    }

    pub fn xfant(&self) -> &str {
        &self.xfant
    }

    pub fn set_xfant(&mut self, xfant: impl Into<String>) {
        self.xfant = xfant.into();
    }

    pub fn ie(&self) -> &str {
        &self.ie
    }

    pub fn set_ie(&mut self, ie: impl Into<String>) {
        self.ie = ie.into();
    }

    pub fn iest(&self) -> &str {
        &self.iest
    }

    pub fn set_iest(&mut self, iest: impl Into<String>) {
        self.iest = iest.into();
    }

    pub fn im(&self) -> &str {
        &self.im
    }

    pub fn set_im(&mut self, im: impl Into<String>) {
        self.im = im.into();
    }

    pub fn cnae(&self) -> &str {
        &self.cnae
    }

    pub fn set_cnae(&mut self, cnae: impl Into<String>) {
        self.cnae = cnae.into();
    }

    pub fn crt(&self) -> Crt {
        self.crt
    }

    pub fn set_crt(&mut self, crt: Crt) {
        self.crt = crt;
    }

    pub fn tpregimeibscbs(&self) -> TpRegimeIBSCBS {
        self.tpregimeibscbs
    }

    pub fn set_tpregimeibscbs(&mut self, tpregimeibscbs: TpRegimeIBSCBS) {
        self.tpregimeibscbs = tpregimeibscbs;
    }

    pub fn isufemit(&self) -> &str {
        &self.isufemit
    }

    pub fn set_isufemit(&mut self, isufemit: impl Into<String>) {
        self.isufemit = isufemit.into();
    }
}
