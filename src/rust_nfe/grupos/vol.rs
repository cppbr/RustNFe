// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::Lacres;
use crate::base::container::Container;

#[derive(Debug, Clone, Default)]
pub struct Vol {
    pub lacres: Container<Lacres>,
    qvol: f64,
    esp: String,
    marca: String,
    nvol: String,
    pesol: f64,
    pesob: f64,
}

impl Vol {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn qvol(&self) -> f64 {
        self.qvol
    }

    pub fn set_qvol(&mut self, qvol: f64) {
        self.qvol = qvol;
    }

    pub fn esp(&self) -> &str {
        &self.esp
    }

    pub fn set_esp(&mut self, esp: impl Into<String>) {
        self.esp = esp.into();
    }

    pub fn marca(&self) -> &str {
        &self.marca
    }

    pub fn set_marca(&mut self, marca: impl Into<String>) {
        self.marca = marca.into();
    }

    pub fn nvol(&self) -> &str {
        &self.nvol
    }

    pub fn set_nvol(&mut self, nvol: impl Into<String>) {
        self.nvol = nvol.into();
    }

    pub fn pesol(&self) -> f64 {
        self.pesol
    }

    pub fn set_pesol(&mut self, pesol: f64) {
        self.pesol = pesol;
    }

    pub fn pesob(&self) -> f64 {
        self.pesob
    }

    pub fn set_pesob(&mut self, pesob: f64) {
        self.pesob = pesob;
    }
}
