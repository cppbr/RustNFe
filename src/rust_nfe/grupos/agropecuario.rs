// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::base::container::Container;

#[derive(Debug, Clone, Default)]
pub struct Defensivo {
    nreceituario: String,
    cpfresptec: String,
}

impl Defensivo {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nreceituario(&self) -> &str {
        &self.nreceituario
    }

    pub fn set_nreceituario(&mut self, nreceituario: impl Into<String>) {
        self.nreceituario = nreceituario.into();
    }

    pub fn cpfresptec(&self) -> &str {
        &self.cpfresptec
    }

    pub fn set_cpfresptec(&mut self, cpfresptec: impl Into<String>) {
        self.cpfresptec = cpfresptec.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct GuiaTransito {
    tpguia: i32,
    ufguia: String,
    serieguia: String,
    nguia: String,
}

impl GuiaTransito {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.tpguia == 0
            && self.ufguia.is_empty()
            && self.serieguia.is_empty()
            && self.nguia.is_empty()
    }

    pub fn tpguia(&self) -> i32 {
        self.tpguia
    }

    pub fn set_tpguia(&mut self, tpguia: i32) {
        self.tpguia = tpguia;
    }

    pub fn ufguia(&self) -> &str {
        &self.ufguia
    }

    pub fn set_ufguia(&mut self, ufguia: impl Into<String>) {
        self.ufguia = ufguia.into();
    }

    pub fn serieguia(&self) -> &str {
        &self.serieguia
    }

    pub fn set_serieguia(&mut self, serieguia: impl Into<String>) {
        self.serieguia = serieguia.into();
    }

    pub fn nguia(&self) -> &str {
        &self.nguia
    }

    pub fn set_nguia(&mut self, nguia: impl Into<String>) {
        self.nguia = nguia.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct Agropecuario {
    pub defensivo: Container<Defensivo>,
    pub guiatransito: GuiaTransito,
}

impl Agropecuario {
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}
