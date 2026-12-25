// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::convnf::{IndAutomotor, TpIdentProd};

/// LC01 - Identificação do produto (NT 2025.002 v1.60).
/// A NT prevê até 500 cIdentProd; o XSD de 14/12/2026 ainda aceita apenas um.
#[derive(Debug, Clone, Default)]
pub struct IdentProd {
    tpidentprod: TpIdentProd,
    cidentprod: Vec<String>,
    indautomotor: IndAutomotor,
}

impl IdentProd {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.tpidentprod == TpIdentProd::None
            && self.cidentprod.is_empty()
            && self.indautomotor == IndAutomotor::None
    }

    pub fn tpidentprod(&self) -> TpIdentProd {
        self.tpidentprod
    }

    pub fn set_tpidentprod(&mut self, tpidentprod: TpIdentProd) {
        self.tpidentprod = tpidentprod;
    }

    pub fn cidentprod(&self) -> &[String] {
        &self.cidentprod
    }

    pub fn set_cidentprod(&mut self, cidentprod: Vec<String>) {
        self.cidentprod = cidentprod;
    }

    pub fn add_cidentprod(&mut self, c_ident_prod: impl Into<String>) {
        self.cidentprod.push(c_ident_prod.into());
    }

    pub fn indautomotor(&self) -> IndAutomotor {
        self.indautomotor
    }

    pub fn set_indautomotor(&mut self, indautomotor: IndAutomotor) {
        self.indautomotor = indautomotor;
    }
}
