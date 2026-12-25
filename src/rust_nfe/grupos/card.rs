// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::convnf::{TBand, TpIntegra};

#[derive(Debug, Clone, Default)]
pub struct Card {
    tpintegra: TpIntegra,
    cnpj: String,
    tband: TBand,
    caut: String,
    cnpjreceb: String,
    idtermpag: String,
}

impl Card {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn tpintegra(&self) -> TpIntegra {
        self.tpintegra
    }

    pub fn set_tpintegra(&mut self, tpintegra: TpIntegra) {
        self.tpintegra = tpintegra;
    }

    pub fn cnpj(&self) -> &str {
        &self.cnpj
    }

    pub fn set_cnpj(&mut self, cnpj: impl Into<String>) {
        self.cnpj = cnpj.into();
    }

    pub fn tband(&self) -> TBand {
        self.tband
    }

    pub fn set_tband(&mut self, tband: TBand) {
        self.tband = tband;
    }

    pub fn caut(&self) -> &str {
        &self.caut
    }

    pub fn set_caut(&mut self, caut: impl Into<String>) {
        self.caut = caut.into();
    }

    pub fn cnpjreceb(&self) -> &str {
        &self.cnpjreceb
    }

    pub fn set_cnpjreceb(&mut self, cnpjreceb: impl Into<String>) {
        self.cnpjreceb = cnpjreceb.into();
    }

    pub fn idtermpag(&self) -> &str {
        &self.idtermpag
    }

    pub fn set_idtermpag(&mut self, idtermpag: impl Into<String>) {
        self.idtermpag = idtermpag.into();
    }
}
