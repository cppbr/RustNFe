// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct Deduc {
    xded: String,
    vded: f64,
}

impl Deduc {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn xded(&self) -> &str {
        &self.xded
    }

    pub fn set_xded(&mut self, xded: impl Into<String>) {
        self.xded = xded.into();
    }

    pub fn vded(&self) -> f64 {
        self.vded
    }

    pub fn set_vded(&mut self, vded: f64) {
        self.vded = vded;
    }
}
