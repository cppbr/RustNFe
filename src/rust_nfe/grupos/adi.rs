// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct Adi {
    nadicao: i32,
    nseqadic: i32,
    cfabricante: String,
    vdescdi: f64,
    ndraw: String,
}

impl Adi {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nadicao(&self) -> i32 {
        self.nadicao
    }

    pub fn set_nadicao(&mut self, nadicao: i32) {
        self.nadicao = nadicao;
    }

    pub fn nseqadic(&self) -> i32 {
        self.nseqadic
    }

    pub fn set_nseqadic(&mut self, nseqadic: i32) {
        self.nseqadic = nseqadic;
    }

    pub fn cfabricante(&self) -> &str {
        &self.cfabricante
    }

    pub fn set_cfabricante(&mut self, cfabricante: impl Into<String>) {
        self.cfabricante = cfabricante.into();
    }

    pub fn vdescdi(&self) -> f64 {
        self.vdescdi
    }

    pub fn set_vdescdi(&mut self, vdescdi: f64) {
        self.vdescdi = vdescdi;
    }

    pub fn ndraw(&self) -> &str {
        &self.ndraw
    }

    pub fn set_ndraw(&mut self, ndraw: impl Into<String>) {
        self.ndraw = ndraw.into();
    }
}
