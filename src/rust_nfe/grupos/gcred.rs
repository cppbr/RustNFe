// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct GCred {
    ccredpresumido: String,
    pcredpresumido: f64,
    vcredpresumido: f64,
}

impl GCred {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn ccredpresumido(&self) -> &str {
        &self.ccredpresumido
    }

    pub fn set_ccredpresumido(&mut self, ccredpresumido: impl Into<String>) {
        self.ccredpresumido = ccredpresumido.into();
    }

    pub fn pcredpresumido(&self) -> f64 {
        self.pcredpresumido
    }

    pub fn set_pcredpresumido(&mut self, pcredpresumido: f64) {
        self.pcredpresumido = pcredpresumido;
    }

    pub fn vcredpresumido(&self) -> f64 {
        self.vcredpresumido
    }

    pub fn set_vcredpresumido(&mut self, vcredpresumido: f64) {
        self.vcredpresumido = vcredpresumido;
    }
}
