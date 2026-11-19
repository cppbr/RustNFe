// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Default)]
pub struct GPagAntecipado {
    refnfe: Vec<String>,
}

impl GPagAntecipado {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn refnfe(&self) -> &[String] {
        &self.refnfe
    }

    pub fn set_refnfe(&mut self, refnfe: Vec<String>) {
        self.refnfe = refnfe;
    }

    pub fn add_refnfe(&mut self, valor: impl Into<String>) {
        self.refnfe.push(valor.into());
    }
}
