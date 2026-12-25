// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

/// VD01 - Grupo de notas de antecipação de pagamento do item (NT 2025.002 v1.60).
/// Substitui o grupo do cabeçalho (BC01, ide->gPagAntecipado), que a SEFAZ deixará de aceitar (RV BC01-10).
#[derive(Debug, Clone, Default)]
pub struct GPagAntecipado {
    refnfe: Vec<String>,
}

impl GPagAntecipado {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.refnfe.is_empty()
    }

    pub fn refnfe(&self) -> &[String] {
        &self.refnfe
    }

    pub fn set_refnfe(&mut self, refnfe: Vec<String>) {
        self.refnfe = refnfe;
    }

    pub fn add_refnfe(&mut self, ref_nfe: impl Into<String>) {
        self.refnfe.push(ref_nfe.into());
    }
}
