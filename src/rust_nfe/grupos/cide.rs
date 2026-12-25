// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct Cide {
    qbcprod: f64,
    valiqprod: f64,
    vcide: f64,
}

impl Cide {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn qbcprod(&self) -> f64 {
        self.qbcprod
    }

    pub fn set_qbcprod(&mut self, qbcprod: f64) {
        self.qbcprod = qbcprod;
    }

    pub fn valiqprod(&self) -> f64 {
        self.valiqprod
    }

    pub fn set_valiqprod(&mut self, valiqprod: f64) {
        self.valiqprod = valiqprod;
    }

    pub fn vcide(&self) -> f64 {
        self.vcide
    }

    pub fn set_vcide(&mut self, vcide: f64) {
        self.vcide = vcide;
    }
}
