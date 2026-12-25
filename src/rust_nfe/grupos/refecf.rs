// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct RefECF {
    r#mod: String,
    necf: String,
    ncoo: String,
}

impl RefECF {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn r#mod(&self) -> &str {
        &self.r#mod
    }

    pub fn set_mod(&mut self, r#mod: impl Into<String>) {
        self.r#mod = r#mod.into();
    }

    pub fn necf(&self) -> &str {
        &self.necf
    }

    pub fn set_necf(&mut self, necf: impl Into<String>) {
        self.necf = necf.into();
    }

    pub fn ncoo(&self) -> &str {
        &self.ncoo
    }

    pub fn set_ncoo(&mut self, ncoo: impl Into<String>) {
        self.ncoo = ncoo.into();
    }
}
