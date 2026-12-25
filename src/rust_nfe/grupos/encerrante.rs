// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct Encerrante {
    nbico: i32,
    nbomba: i32,
    ntanque: i32,
    vencini: f64,
    vencfin: f64,
    pbio: f64,
}

impl Encerrante {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nbico(&self) -> i32 {
        self.nbico
    }

    pub fn set_nbico(&mut self, nbico: i32) {
        self.nbico = nbico;
    }

    pub fn nbomba(&self) -> i32 {
        self.nbomba
    }

    pub fn set_nbomba(&mut self, nbomba: i32) {
        self.nbomba = nbomba;
    }

    pub fn ntanque(&self) -> i32 {
        self.ntanque
    }

    pub fn set_ntanque(&mut self, ntanque: i32) {
        self.ntanque = ntanque;
    }

    pub fn vencini(&self) -> f64 {
        self.vencini
    }

    pub fn set_vencini(&mut self, vencini: f64) {
        self.vencini = vencini;
    }

    pub fn vencfin(&self) -> f64 {
        self.vencfin
    }

    pub fn set_vencfin(&mut self, vencfin: f64) {
        self.vencfin = vencfin;
    }

    /// Acesso legado: preferir Comb::get_pBio()/set_pBio().
    pub fn pbio(&self) -> f64 {
        self.pbio
    }

    pub fn set_pbio(&mut self, pbio: f64) {
        self.pbio = pbio;
    }
}
