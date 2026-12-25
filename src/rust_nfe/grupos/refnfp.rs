// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct RefNFP {
    cuf: i32,
    aamm: String,
    cnpj: String,
    cpf: String,
    ie: String,
    r#mod: String,
    serie: i32,
    nnf: i32,
}

impl RefNFP {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn cuf(&self) -> i32 {
        self.cuf
    }

    pub fn set_cuf(&mut self, cuf: i32) {
        self.cuf = cuf;
    }

    pub fn aamm(&self) -> &str {
        &self.aamm
    }

    pub fn set_aamm(&mut self, aamm: impl Into<String>) {
        self.aamm = aamm.into();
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

    pub fn ie(&self) -> &str {
        &self.ie
    }

    pub fn set_ie(&mut self, ie: impl Into<String>) {
        self.ie = ie.into();
    }

    pub fn r#mod(&self) -> &str {
        &self.r#mod
    }

    pub fn set_mod(&mut self, r#mod: impl Into<String>) {
        self.r#mod = r#mod.into();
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
}
