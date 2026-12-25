// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct VeicTransp {
    placa: String,
    uf: String,
    rntc: String,
}

impl VeicTransp {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn placa(&self) -> &str {
        &self.placa
    }

    pub fn set_placa(&mut self, placa: impl Into<String>) {
        self.placa = placa.into();
    }

    pub fn uf(&self) -> &str {
        &self.uf
    }

    pub fn set_uf(&mut self, uf: impl Into<String>) {
        self.uf = uf.into();
    }

    pub fn rntc(&self) -> &str {
        &self.rntc
    }

    pub fn set_rntc(&mut self, rntc: impl Into<String>) {
        self.rntc = rntc.into();
    }
}
