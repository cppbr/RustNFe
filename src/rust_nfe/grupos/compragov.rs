// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::convnf::{TpEnteGov, TpOperGov};

#[derive(Debug, Default)]
pub struct GCompraGov {
    tpentegov: TpEnteGov,
    predutor: f64,
    tpopergov: TpOperGov,
    refdfeant: Vec<String>,
}

impl GCompraGov {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn tpentegov(&self) -> TpEnteGov {
        self.tpentegov
    }

    pub fn set_tpentegov(&mut self, tpentegov: TpEnteGov) {
        self.tpentegov = tpentegov;
    }

    pub fn predutor(&self) -> f64 {
        self.predutor
    }

    pub fn set_predutor(&mut self, predutor: f64) {
        self.predutor = predutor;
    }

    pub fn tpopergov(&self) -> TpOperGov {
        self.tpopergov
    }

    pub fn set_tpopergov(&mut self, tpopergov: TpOperGov) {
        self.tpopergov = tpopergov;
    }

    pub fn refdfeant(&self) -> &[String] {
        &self.refdfeant
    }

    pub fn set_refdfeant(&mut self, refdfeant: Vec<String>) {
        self.refdfeant = refdfeant;
    }

    pub fn add_refdfeant(&mut self, valor: impl Into<String>) {
        self.refdfeant.push(valor.into());
    }
}
