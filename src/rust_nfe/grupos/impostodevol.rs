// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct ImpostoDevol {
    pdevol: f64,
    vipidevol: f64,
}

impl ImpostoDevol {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn pdevol(&self) -> f64 {
        self.pdevol
    }

    pub fn set_pdevol(&mut self, pdevol: f64) {
        self.pdevol = pdevol;
    }

    pub fn vipidevol(&self) -> f64 {
        self.vipidevol
    }

    pub fn set_vipidevol(&mut self, vipidevol: f64) {
        self.vipidevol = vipidevol;
    }
}
