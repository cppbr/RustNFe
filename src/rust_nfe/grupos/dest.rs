// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::{EnderDest, GIdentificacaoAdicional};
use crate::convnf::IndIEDest;

#[derive(Debug, Clone, Default)]
pub struct Dest {
    pub enderdest: EnderDest,
    // E21
    pub gidentificacaoadicional: GIdentificacaoAdicional,
    cnpj: String,
    cpf: String,
    idestrangeiro_informado: bool,
    idestrangeiro: String,
    xnome: String,
    indiedest: IndIEDest,
    ie: String,
    isuf: String,
    im: String,
    email: String,
    // E20
    ccibobra: String,
}

impl Dest {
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

    /// O documento foi informado, mesmo que em branco. É o caso do comprador no exterior sem
    /// documento, em que a tag é gerada vazia.
    pub fn has_idestrangeiro(&self) -> bool {
        self.idestrangeiro_informado
    }

    pub fn idestrangeiro(&self) -> &str {
        &self.idestrangeiro
    }

    pub fn set_idestrangeiro(&mut self, idestrangeiro: impl Into<String>) {
        self.idestrangeiro_informado = true;
        self.idestrangeiro = idestrangeiro.into();
    }

    pub fn xnome(&self) -> &str {
        &self.xnome
    }

    pub fn set_xnome(&mut self, xnome: impl Into<String>) {
        self.xnome = xnome.into();
    }

    pub fn indiedest(&self) -> IndIEDest {
        self.indiedest
    }

    pub fn set_indiedest(&mut self, indiedest: IndIEDest) {
        self.indiedest = indiedest;
    }

    pub fn ie(&self) -> &str {
        &self.ie
    }

    pub fn set_ie(&mut self, ie: impl Into<String>) {
        self.ie = ie.into();
    }

    pub fn isuf(&self) -> &str {
        &self.isuf
    }

    pub fn set_isuf(&mut self, isuf: impl Into<String>) {
        self.isuf = isuf.into();
    }

    pub fn im(&self) -> &str {
        &self.im
    }

    pub fn set_im(&mut self, im: impl Into<String>) {
        self.im = im.into();
    }

    pub fn email(&self) -> &str {
        &self.email
    }

    pub fn set_email(&mut self, email: impl Into<String>) {
        self.email = email.into();
    }

    pub fn ccibobra(&self) -> &str {
        &self.ccibobra
    }

    pub fn set_ccibobra(&mut self, ccibobra: impl Into<String>) {
        self.ccibobra = ccibobra.into();
    }
}
