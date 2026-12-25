// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct Exporta {
    ufsaidapais: String,
    xlocexporta: String,
    xlocdespacho: String,
}

impl Exporta {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn ufsaidapais(&self) -> &str {
        &self.ufsaidapais
    }

    pub fn set_ufsaidapais(&mut self, ufsaidapais: impl Into<String>) {
        self.ufsaidapais = ufsaidapais.into();
    }

    pub fn xlocexporta(&self) -> &str {
        &self.xlocexporta
    }

    pub fn set_xlocexporta(&mut self, xlocexporta: impl Into<String>) {
        self.xlocexporta = xlocexporta.into();
    }

    pub fn xlocdespacho(&self) -> &str {
        &self.xlocdespacho
    }

    pub fn set_xlocdespacho(&mut self, xlocdespacho: impl Into<String>) {
        self.xlocdespacho = xlocdespacho.into();
    }
}
