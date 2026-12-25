// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct Avulsa {
    cnpj: String,
    xorgao: String,
    matr: String,
    xagente: String,
    fone: String,
    uf: String,
    ndar: String,
    demi: Option<String>,
    vdar: f64,
    repemi: String,
    dpag: Option<String>,
}

impl Avulsa {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn cnpj(&self) -> &str {
        &self.cnpj
    }

    pub fn set_cnpj(&mut self, cnpj: impl Into<String>) {
        self.cnpj = cnpj.into();
    }

    pub fn xorgao(&self) -> &str {
        &self.xorgao
    }

    pub fn set_xorgao(&mut self, xorgao: impl Into<String>) {
        self.xorgao = xorgao.into();
    }

    pub fn matr(&self) -> &str {
        &self.matr
    }

    pub fn set_matr(&mut self, matr: impl Into<String>) {
        self.matr = matr.into();
    }

    pub fn xagente(&self) -> &str {
        &self.xagente
    }

    pub fn set_xagente(&mut self, xagente: impl Into<String>) {
        self.xagente = xagente.into();
    }

    pub fn fone(&self) -> &str {
        &self.fone
    }

    pub fn set_fone(&mut self, fone: impl Into<String>) {
        self.fone = fone.into();
    }

    pub fn uf(&self) -> &str {
        &self.uf
    }

    pub fn set_uf(&mut self, uf: impl Into<String>) {
        self.uf = uf.into();
    }

    pub fn ndar(&self) -> &str {
        &self.ndar
    }

    pub fn set_ndar(&mut self, ndar: impl Into<String>) {
        self.ndar = ndar.into();
    }

    pub fn demi(&self) -> Option<&str> {
        self.demi.as_deref()
    }

    pub fn set_demi(&mut self, demi: Option<String>) {
        self.demi = demi;
    }

    pub fn vdar(&self) -> f64 {
        self.vdar
    }

    pub fn set_vdar(&mut self, vdar: f64) {
        self.vdar = vdar;
    }

    pub fn repemi(&self) -> &str {
        &self.repemi
    }

    pub fn set_repemi(&mut self, repemi: impl Into<String>) {
        self.repemi = repemi.into();
    }

    pub fn dpag(&self) -> Option<&str> {
        self.dpag.as_deref()
    }

    pub fn set_dpag(&mut self, dpag: Option<String>) {
        self.dpag = dpag;
    }
}
