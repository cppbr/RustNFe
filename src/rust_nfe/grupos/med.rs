// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct Med {
    cprodanvisa: String,
    xmotivoisencao: String,
    vpmc: f64,
}

impl Med {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn cprodanvisa(&self) -> &str {
        &self.cprodanvisa
    }

    pub fn set_cprodanvisa(&mut self, cprodanvisa: impl Into<String>) {
        self.cprodanvisa = cprodanvisa.into();
    }

    pub fn xmotivoisencao(&self) -> &str {
        &self.xmotivoisencao
    }

    pub fn set_xmotivoisencao(&mut self, xmotivoisencao: impl Into<String>) {
        self.xmotivoisencao = xmotivoisencao.into();
    }

    pub fn vpmc(&self) -> f64 {
        self.vpmc
    }

    pub fn set_vpmc(&mut self, vpmc: f64) {
        self.vpmc = vpmc;
    }
}
