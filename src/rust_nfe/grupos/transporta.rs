// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct Transporta {
    cnpj: String,
    cpf: String,
    xnome: String,
    ie: String,
    xender: String,
    xmun: String,
    uf: String,
}

impl Transporta {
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

    pub fn ie(&self) -> &str {
        &self.ie
    }

    pub fn set_ie(&mut self, ie: impl Into<String>) {
        self.ie = ie.into();
    }

    pub fn xender(&self) -> &str {
        &self.xender
    }

    pub fn set_xender(&mut self, xender: impl Into<String>) {
        self.xender = xender.into();
    }

    pub fn xmun(&self) -> &str {
        &self.xmun
    }

    pub fn set_xmun(&mut self, xmun: impl Into<String>) {
        self.xmun = xmun.into();
    }

    pub fn uf(&self) -> &str {
        &self.uf
    }

    pub fn set_uf(&mut self, uf: impl Into<String>) {
        self.uf = uf.into();
    }
}
