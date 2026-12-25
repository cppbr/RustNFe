// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct ObsFisco {
    xcampo: String,
    xtexto: String,
}

impl ObsFisco {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn xcampo(&self) -> &str {
        &self.xcampo
    }

    pub fn set_xcampo(&mut self, xcampo: impl Into<String>) {
        self.xcampo = xcampo.into();
    }

    pub fn xtexto(&self) -> &str {
        &self.xtexto
    }

    pub fn set_xtexto(&mut self, xtexto: impl Into<String>) {
        self.xtexto = xtexto.into();
    }
}
