// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::convnf::TpArma;

#[derive(Debug, Clone, Default)]
pub struct Arma {
    tparma: TpArma,
    nserie: String,
    ncano: String,
    descr: String,
}

impl Arma {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn tparma(&self) -> TpArma {
        self.tparma
    }

    pub fn set_tparma(&mut self, tparma: TpArma) {
        self.tparma = tparma;
    }

    pub fn nserie(&self) -> &str {
        &self.nserie
    }

    pub fn set_nserie(&mut self, nserie: impl Into<String>) {
        self.nserie = nserie.into();
    }

    pub fn ncano(&self) -> &str {
        &self.ncano
    }

    pub fn set_ncano(&mut self, ncano: impl Into<String>) {
        self.ncano = ncano.into();
    }

    pub fn descr(&self) -> &str {
        &self.descr
    }

    pub fn set_descr(&mut self, descr: impl Into<String>) {
        self.descr = descr.into();
    }
}
