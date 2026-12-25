// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct Ii {
    vbc: f64,
    vdespadu: f64,
    vii: f64,
    viof: f64,
}

impl Ii {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vbc(&self) -> f64 {
        self.vbc
    }

    pub fn set_vbc(&mut self, vbc: f64) {
        self.vbc = vbc;
    }

    pub fn vdespadu(&self) -> f64 {
        self.vdespadu
    }

    pub fn set_vdespadu(&mut self, vdespadu: f64) {
        self.vdespadu = vdespadu;
    }

    pub fn vii(&self) -> f64 {
        self.vii
    }

    pub fn set_vii(&mut self, vii: f64) {
        self.vii = vii;
    }

    pub fn viof(&self) -> f64 {
        self.viof
    }

    pub fn set_viof(&mut self, viof: f64) {
        self.viof = viof;
    }
}
