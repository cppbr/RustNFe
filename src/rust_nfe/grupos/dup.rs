// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct Dup {
    ndup: String,
    // AAAA-MM-DD
    dvenc: Option<String>,
    vdup: f64,
}

impl Dup {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn ndup(&self) -> &str {
        &self.ndup
    }

    pub fn set_ndup(&mut self, ndup: impl Into<String>) {
        self.ndup = ndup.into();
    }

    pub fn dvenc(&self) -> Option<&str> {
        self.dvenc.as_deref()
    }

    pub fn set_dvenc(&mut self, dvenc: Option<String>) {
        self.dvenc = dvenc;
    }

    pub fn vdup(&self) -> f64 {
        self.vdup
    }

    pub fn set_vdup(&mut self, vdup: f64) {
        self.vdup = vdup;
    }
}
