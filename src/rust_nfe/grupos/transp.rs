// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::{Reboque, RetTransp, Transporta, VeicTransp, Vol};
use crate::base::container::Container;
use crate::convnf::ModFrete;

#[derive(Debug, Clone, Default)]
pub struct Transp {
    pub transporta: Transporta,
    pub rettransp: RetTransp,
    pub veictransp: VeicTransp,
    pub reboque: Container<Reboque>,
    pub vol: Container<Vol>,
    modfrete: ModFrete,
    vagao: String,
    balsa: String,
}

impl Transp {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn modfrete(&self) -> ModFrete {
        self.modfrete
    }

    pub fn set_modfrete(&mut self, modfrete: ModFrete) {
        self.modfrete = modfrete;
    }

    pub fn vagao(&self) -> &str {
        &self.vagao
    }

    pub fn set_vagao(&mut self, vagao: impl Into<String>) {
        self.vagao = vagao.into();
    }

    pub fn balsa(&self) -> &str {
        &self.balsa
    }

    pub fn set_balsa(&mut self, balsa: impl Into<String>) {
        self.balsa = balsa.into();
    }
}
