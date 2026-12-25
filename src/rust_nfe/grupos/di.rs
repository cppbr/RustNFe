// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::Adi;
use crate::base::container::Container;
use crate::convnf::{TpIntermedio, TpViaTransp};

#[derive(Debug, Clone, Default)]
pub struct Di {
    pub adi: Container<Adi>,
    ndi: String,
    // Formato: “AAAA-MM-DD”
    ddi: Option<String>,
    xlocdesemb: String,
    ufdesemb: String,
    // Formato: “AAAA-MM-DD”
    ddesemb: Option<String>,
    tpviatransp: TpViaTransp,
    vafrmm: f64,
    tpintermedio: TpIntermedio,
    cnpj: String,
    cpf: String,
    ufterceiro: String,
    cexportador: String,
}

impl Di {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn ndi(&self) -> &str {
        &self.ndi
    }

    pub fn set_ndi(&mut self, ndi: impl Into<String>) {
        self.ndi = ndi.into();
    }

    pub fn ddi(&self) -> Option<&str> {
        self.ddi.as_deref()
    }

    pub fn set_ddi(&mut self, ddi: Option<String>) {
        self.ddi = ddi;
    }

    pub fn xlocdesemb(&self) -> &str {
        &self.xlocdesemb
    }

    pub fn set_xlocdesemb(&mut self, xlocdesemb: impl Into<String>) {
        self.xlocdesemb = xlocdesemb.into();
    }

    pub fn ufdesemb(&self) -> &str {
        &self.ufdesemb
    }

    pub fn set_ufdesemb(&mut self, ufdesemb: impl Into<String>) {
        self.ufdesemb = ufdesemb.into();
    }

    pub fn ddesemb(&self) -> Option<&str> {
        self.ddesemb.as_deref()
    }

    pub fn set_ddesemb(&mut self, ddesemb: Option<String>) {
        self.ddesemb = ddesemb;
    }

    pub fn tpviatransp(&self) -> TpViaTransp {
        self.tpviatransp
    }

    pub fn set_tpviatransp(&mut self, tpviatransp: TpViaTransp) {
        self.tpviatransp = tpviatransp;
    }

    pub fn vafrmm(&self) -> f64 {
        self.vafrmm
    }

    pub fn set_vafrmm(&mut self, vafrmm: f64) {
        self.vafrmm = vafrmm;
    }

    pub fn tpintermedio(&self) -> TpIntermedio {
        self.tpintermedio
    }

    pub fn set_tpintermedio(&mut self, tpintermedio: TpIntermedio) {
        self.tpintermedio = tpintermedio;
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

    pub fn ufterceiro(&self) -> &str {
        &self.ufterceiro
    }

    pub fn set_ufterceiro(&mut self, ufterceiro: impl Into<String>) {
        self.ufterceiro = ufterceiro.into();
    }

    pub fn cexportador(&self) -> &str {
        &self.cexportador
    }

    pub fn set_cexportador(&mut self, cexportador: impl Into<String>) {
        self.cexportador = cexportador.into();
    }
}
