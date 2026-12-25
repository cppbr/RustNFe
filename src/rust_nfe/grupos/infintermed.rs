// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct InfIntermed {
    cnpj: String,
    idcadinttran: String,
}

impl InfIntermed {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn cnpj(&self) -> &str {
        &self.cnpj
    }

    pub fn set_cnpj(&mut self, cnpj: impl Into<String>) {
        self.cnpj = cnpj.into();
    }

    pub fn idcadinttran(&self) -> String {
        self.idcadinttran.to_string()
    }

    pub fn set_idcadinttran(&mut self, idcadinttran: impl Into<String>) {
        self.idcadinttran = idcadinttran.into();
    }
}
