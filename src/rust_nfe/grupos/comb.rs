// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::{Cide, Encerrante, OrigComb};
use crate::base::container::Container;

#[derive(Debug, Clone, Default)]
pub struct Comb {
    pub cide: Cide,
    pub encerrante: Encerrante,
    pub origcomb: Container<OrigComb>,
    pbio: f64,
    pbio_informado: bool,
    cprodanp: i32,
    descanp: String,
    pglp: f64,
    pgnn: f64,
    pgni: f64,
    vpart: f64,
    codif: String,
    qtemp: f64,
    ufcons: String,
}

impl Comb {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn cprodanp(&self) -> i32 {
        self.cprodanp
    }

    pub fn set_cprodanp(&mut self, cprodanp: i32) {
        self.cprodanp = cprodanp;
    }

    pub fn descanp(&self) -> &str {
        &self.descanp
    }

    pub fn set_descanp(&mut self, descanp: impl Into<String>) {
        self.descanp = descanp.into();
    }

    pub fn pglp(&self) -> f64 {
        self.pglp
    }

    pub fn set_pglp(&mut self, pglp: f64) {
        self.pglp = pglp;
    }

    pub fn pgnn(&self) -> f64 {
        self.pgnn
    }

    pub fn set_pgnn(&mut self, pgnn: f64) {
        self.pgnn = pgnn;
    }

    pub fn pgni(&self) -> f64 {
        self.pgni
    }

    pub fn set_pgni(&mut self, pgni: f64) {
        self.pgni = pgni;
    }

    pub fn vpart(&self) -> f64 {
        self.vpart
    }

    pub fn set_vpart(&mut self, vpart: f64) {
        self.vpart = vpart;
    }

    pub fn codif(&self) -> &str {
        &self.codif
    }

    pub fn set_codif(&mut self, codif: impl Into<String>) {
        self.codif = codif.into();
    }

    pub fn qtemp(&self) -> f64 {
        self.qtemp
    }

    pub fn set_qtemp(&mut self, qtemp: f64) {
        self.qtemp = qtemp;
    }

    pub fn ufcons(&self) -> &str {
        &self.ufcons
    }

    pub fn set_ufcons(&mut self, ufcons: impl Into<String>) {
        self.ufcons = ufcons.into();
    }

    pub fn pbio(&self) -> f64 {
        if self.pbio_informado {
            self.pbio
        } else {
            self.encerrante.pbio()
        }
    }

    pub fn set_pbio(&mut self, pbio: f64) {
        self.pbio = pbio;
        self.pbio_informado = true;
    }
}
