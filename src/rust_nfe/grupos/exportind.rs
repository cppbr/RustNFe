// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct ExportInd {
    nre: String,
    chnfe: String,
    qexport: f64,
}

impl ExportInd {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nre(&self) -> &str {
        &self.nre
    }

    pub fn set_nre(&mut self, nre: impl Into<String>) {
        self.nre = nre.into();
    }

    pub fn chnfe(&self) -> &str {
        &self.chnfe
    }

    pub fn set_chnfe(&mut self, chnfe: impl Into<String>) {
        self.chnfe = chnfe.into();
    }

    pub fn qexport(&self) -> f64 {
        self.qexport
    }

    pub fn set_qexport(&mut self, qexport: f64) {
        self.qexport = qexport;
    }
}
