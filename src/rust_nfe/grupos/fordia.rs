// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct ForDia {
    dia: i32,
    qtde: f64,
}

impl ForDia {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn dia(&self) -> i32 {
        self.dia
    }

    pub fn set_dia(&mut self, dia: i32) {
        self.dia = dia;
    }

    pub fn qtde(&self) -> f64 {
        self.qtde
    }

    pub fn set_qtde(&mut self, qtde: f64) {
        self.qtde = qtde;
    }
}
