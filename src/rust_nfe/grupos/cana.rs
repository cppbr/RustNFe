// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::{Deduc, ForDia};
use crate::base::container::Container;

#[derive(Debug, Clone, Default)]
pub struct Cana {
    pub fordia: Container<ForDia>,
    pub deduc: Container<Deduc>,
    safra: String,
    r#ref: String,
    // ZC07
    qtotmes: f64,
    // ZC08
    qtotant: f64,
    // ZC09
    qtotger: f64,
    // ZC13
    vfor: f64,
    // ZC14
    vtotded: f64,
    // ZC15
    vliqfor: f64,
}

impl Cana {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn safra(&self) -> &str {
        &self.safra
    }

    pub fn set_safra(&mut self, safra: impl Into<String>) {
        self.safra = safra.into();
    }

    pub fn r#ref(&self) -> &str {
        &self.r#ref
    }

    pub fn set_ref(&mut self, r#ref: impl Into<String>) {
        self.r#ref = r#ref.into();
    }

    pub fn qtotmes(&self) -> f64 {
        self.qtotmes
    }

    pub fn set_qtotmes(&mut self, qtotmes: f64) {
        self.qtotmes = qtotmes;
    }

    pub fn qtotant(&self) -> f64 {
        self.qtotant
    }

    pub fn set_qtotant(&mut self, qtotant: f64) {
        self.qtotant = qtotant;
    }

    pub fn qtotger(&self) -> f64 {
        self.qtotger
    }

    pub fn set_qtotger(&mut self, qtotger: f64) {
        self.qtotger = qtotger;
    }

    pub fn vfor(&self) -> f64 {
        self.vfor
    }

    pub fn set_vfor(&mut self, vfor: f64) {
        self.vfor = vfor;
    }

    pub fn vtotded(&self) -> f64 {
        self.vtotded
    }

    pub fn set_vtotded(&mut self, vtotded: f64) {
        self.vtotded = vtotded;
    }

    pub fn vliqfor(&self) -> f64 {
        self.vliqfor
    }

    pub fn set_vliqfor(&mut self, vliqfor: f64) {
        self.vliqfor = vliqfor;
    }
}
