// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug)]
pub struct Retirada {
    cnpj: String,
    cpf: String,
    xnome: String,
    xlgr: String,
    nro: String,
    xcpl: String,
    xbairro: String,
    cmun: i32,
    xmun: String,
    uf: String,
    cep: i32,
    cpais: i32,
    xpais: String,
    fone: String,
    email: String,
    ie: String,
}

impl Default for Retirada {
    fn default() -> Self {
        Self {
            cnpj: Default::default(),
            cpf: Default::default(),
            xnome: Default::default(),
            xlgr: Default::default(),
            nro: String::from("0"),
            xcpl: Default::default(),
            xbairro: Default::default(),
            cmun: Default::default(),
            xmun: Default::default(),
            uf: Default::default(),
            cep: Default::default(),
            cpais: Default::default(),
            xpais: Default::default(),
            fone: Default::default(),
            email: Default::default(),
            ie: Default::default(),
        }
    }
}

impl Retirada {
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

    pub fn xlgr(&self) -> &str {
        &self.xlgr
    }

    pub fn set_xlgr(&mut self, xlgr: impl Into<String>) {
        self.xlgr = xlgr.into();
    }

    pub fn nro(&self) -> i32 {
        self.nro.trim().parse().unwrap_or_default()
    }

    pub fn set_nro(&mut self, nro: i32) {
        self.nro = nro.to_string();
    }

    pub fn nro_texto(&self) -> &str {
        &self.nro
    }

    pub fn set_nro_texto(&mut self, nro: impl Into<String>) {
        self.nro = nro.into();
    }

    pub fn xcpl(&self) -> &str {
        &self.xcpl
    }

    pub fn set_xcpl(&mut self, xcpl: impl Into<String>) {
        self.xcpl = xcpl.into();
    }

    pub fn xbairro(&self) -> &str {
        &self.xbairro
    }

    pub fn set_xbairro(&mut self, xbairro: impl Into<String>) {
        self.xbairro = xbairro.into();
    }

    pub fn cmun(&self) -> i32 {
        self.cmun
    }

    pub fn set_cmun(&mut self, cmun: i32) {
        self.cmun = cmun;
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

    pub fn cep(&self) -> i32 {
        self.cep
    }

    pub fn set_cep(&mut self, cep: i32) {
        self.cep = cep;
    }

    pub fn cpais(&self) -> i32 {
        self.cpais
    }

    pub fn set_cpais(&mut self, cpais: i32) {
        self.cpais = cpais;
    }

    pub fn xpais(&self) -> &str {
        &self.xpais
    }

    pub fn set_xpais(&mut self, xpais: impl Into<String>) {
        self.xpais = xpais.into();
    }

    pub fn fone(&self) -> &str {
        &self.fone
    }

    pub fn set_fone(&mut self, fone: impl Into<String>) {
        self.fone = fone.into();
    }

    pub fn email(&self) -> &str {
        &self.email
    }

    pub fn set_email(&mut self, email: impl Into<String>) {
        self.email = email.into();
    }

    pub fn ie(&self) -> &str {
        &self.ie
    }

    pub fn set_ie(&mut self, ie: impl Into<String>) {
        self.ie = ie.into();
    }
}
