// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::{Cofins, CofinsST, IbsCbs, Icms, IcmsUFDest, Ii, Ipi, Is, IssQN, Pis, PisST};

#[derive(Debug, Clone, Default)]
pub struct Imposto {
    pub icms: Icms,
    pub icmsufdest: IcmsUFDest,
    pub ipi: Ipi,
    pub ii: Ii,
    pub pis: Pis,
    pub pisst: PisST,
    pub cofins: Cofins,
    pub cofinsst: CofinsST,
    pub issqn: IssQN,
    // UB01
    pub is: Is,
    // UB12
    pub ibscbs: IbsCbs,
    vtottrib: f64,
}

impl Imposto {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vtottrib(&self) -> f64 {
        self.vtottrib
    }

    pub fn set_vtottrib(&mut self, vtottrib: f64) {
        self.vtottrib = vtottrib;
    }
}
