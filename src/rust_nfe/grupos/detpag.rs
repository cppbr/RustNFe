// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::Card;
use crate::base::convdf::UF;
use crate::convnf::{IndPag, TPag};

#[derive(Debug)]
pub struct DetPag {
    pub card: Card,
    indpag: IndPag,
    tpag: TPag,
    vpag: f64,
    xpag: String,
    dpag: Option<String>,
    cnpjpag: String,
    ufpag: UF,
    cnpjreceb: String,
    ufreceb: UF,
}

impl Default for DetPag {
    fn default() -> Self {
        Self {
            card: Default::default(),
            indpag: Default::default(),
            tpag: Default::default(),
            vpag: Default::default(),
            xpag: Default::default(),
            dpag: Default::default(),
            cnpjpag: Default::default(),
            ufpag: UF::None,
            cnpjreceb: Default::default(),
            ufreceb: UF::None,
        }
    }
}

impl DetPag {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn indpag(&self) -> IndPag {
        self.indpag
    }

    pub fn set_indpag(&mut self, indpag: IndPag) {
        self.indpag = indpag;
    }

    pub fn tpag(&self) -> TPag {
        self.tpag
    }

    pub fn set_tpag(&mut self, tpag: TPag) {
        self.tpag = tpag;
    }

    pub fn vpag(&self) -> f64 {
        self.vpag
    }

    pub fn set_vpag(&mut self, vpag: f64) {
        self.vpag = vpag;
    }

    pub fn xpag(&self) -> &str {
        &self.xpag
    }

    pub fn set_xpag(&mut self, xpag: impl Into<String>) {
        self.xpag = xpag.into();
    }

    pub fn dpag(&self) -> Option<&str> {
        self.dpag.as_deref()
    }

    pub fn set_dpag(&mut self, dpag: Option<String>) {
        self.dpag = dpag;
    }

    pub fn cnpjpag(&self) -> &str {
        &self.cnpjpag
    }

    pub fn set_cnpjpag(&mut self, cnpjpag: impl Into<String>) {
        self.cnpjpag = cnpjpag.into();
    }

    pub fn ufpag(&self) -> UF {
        self.ufpag
    }

    pub fn set_ufpag(&mut self, ufpag: UF) {
        self.ufpag = ufpag;
    }

    pub fn cnpjreceb(&self) -> &str {
        &self.cnpjreceb
    }

    pub fn set_cnpjreceb(&mut self, cnpjreceb: impl Into<String>) {
        self.cnpjreceb = cnpjreceb.into();
    }

    pub fn ufreceb(&self) -> UF {
        self.ufreceb
    }

    pub fn set_ufreceb(&mut self, ufreceb: UF) {
        self.ufreceb = ufreceb;
    }
}
