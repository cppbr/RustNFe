// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::DetPag;
use crate::base::container::Container;

#[derive(Debug, Clone, Default)]
pub struct Pag {
    pub detpag: Container<DetPag>,
    vtroco: f64,
}

impl Pag {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vtroco(&self) -> f64 {
        self.vtroco
    }

    pub fn set_vtroco(&mut self, vtroco: f64) {
        self.vtroco = vtroco;
    }
}
