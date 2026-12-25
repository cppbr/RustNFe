// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::{DfeReferenciado, GPagAntecipado, Imposto, ImpostoDevol, ObsItem, Prod};
use crate::base::container::Container;

#[derive(Debug, Clone, Default)]
pub struct Det {
    pub prod: Prod,
    pub imposto: Imposto,
    pub impostodevol: ImpostoDevol,
    pub obsitem: ObsItem,
    // VC01 - container 0-99
    pub dfereferenciado: Container<DfeReferenciado>,
    // VD01
    pub gpagantecipado: GPagAntecipado,
    // V01 abaixo de impostoDevol
    infadprod: String,
    // VB01
    vitem: f64,
}

impl Det {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn infadprod(&self) -> &str {
        &self.infadprod
    }

    pub fn set_infadprod(&mut self, infadprod: impl Into<String>) {
        self.infadprod = infadprod.into();
    }

    pub fn vitem(&self) -> f64 {
        self.vitem
    }

    pub fn set_vitem(&mut self, vitem: f64) {
        self.vitem = vitem;
    }
}
