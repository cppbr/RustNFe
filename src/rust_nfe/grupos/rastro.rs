// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct Rastro {
    nlote: String,
    qlote: f64,
    // Formato: “AAAA-MM-DD”
    dfab: Option<String>,
    // Formato: “AAAA-MM-DD”
    dval: Option<String>,
    cagreg: String,
}

impl Rastro {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nlote(&self) -> &str {
        &self.nlote
    }

    pub fn set_nlote(&mut self, nlote: impl Into<String>) {
        self.nlote = nlote.into();
    }

    pub fn qlote(&self) -> f64 {
        self.qlote
    }

    pub fn set_qlote(&mut self, qlote: f64) {
        self.qlote = qlote;
    }

    pub fn dfab(&self) -> Option<&str> {
        self.dfab.as_deref()
    }

    pub fn set_dfab(&mut self, dfab: Option<String>) {
        self.dfab = dfab;
    }

    pub fn dval(&self) -> Option<&str> {
        self.dval.as_deref()
    }

    pub fn set_dval(&mut self, dval: Option<String>) {
        self.dval = dval;
    }

    pub fn cagreg(&self) -> &str {
        &self.cagreg
    }

    pub fn set_cagreg(&mut self, cagreg: impl Into<String>) {
        self.cagreg = cagreg.into();
    }
}
