// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

/// C23 / E21 - Identificação adicional do emitente ou do destinatário (NT 2025.002 v1.60).
/// Informar apenas um: o CPF quando a identificação principal for CNPJ, ou o CNPJ quando for CPF.
#[derive(Debug, Clone, Default)]
pub struct GIdentificacaoAdicional {
    cpfadicional: String,
    cnpjadicional: String,
}

impl GIdentificacaoAdicional {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.cpfadicional.is_empty() && self.cnpjadicional.is_empty()
    }

    pub fn cpfadicional(&self) -> &str {
        &self.cpfadicional
    }

    pub fn set_cpfadicional(&mut self, cpfadicional: impl Into<String>) {
        self.cpfadicional = cpfadicional.into();
    }

    pub fn cnpjadicional(&self) -> &str {
        &self.cnpjadicional
    }

    pub fn set_cnpjadicional(&mut self, cnpjadicional: impl Into<String>) {
        self.cnpjadicional = cnpjadicional.into();
    }
}
