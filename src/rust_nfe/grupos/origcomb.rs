// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::convnf::IndImport;

#[derive(Debug, Clone, Default)]
pub struct OrigComb {
    indimport: IndImport,
    cuforig: i32,
    porig: f64,
}

impl OrigComb {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn indimport(&self) -> IndImport {
        self.indimport
    }

    pub fn set_indimport(&mut self, indimport: IndImport) {
        self.indimport = indimport;
    }

    pub fn cuforig(&self) -> i32 {
        self.cuforig
    }

    pub fn set_cuforig(&mut self, cuforig: i32) {
        self.cuforig = cuforig;
    }

    pub fn porig(&self) -> f64 {
        self.porig
    }

    pub fn set_porig(&mut self, porig: f64) {
        self.porig = porig;
    }
}
