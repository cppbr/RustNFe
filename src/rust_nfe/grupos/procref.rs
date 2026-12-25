// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::convnf::{IndProc, TpAto};

#[derive(Debug, Clone, Default)]
pub struct ProcRef {
    nproc: String,
    indproc: IndProc,
    tpato: TpAto,
}

impl ProcRef {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nproc(&self) -> &str {
        &self.nproc
    }

    pub fn set_nproc(&mut self, nproc: impl Into<String>) {
        self.nproc = nproc.into();
    }

    pub fn indproc(&self) -> IndProc {
        self.indproc
    }

    pub fn set_indproc(&mut self, indproc: IndProc) {
        self.indproc = indproc;
    }

    pub fn tpato(&self) -> TpAto {
        self.tpato
    }

    pub fn set_tpato(&mut self, tpato: TpAto) {
        self.tpato = tpato;
    }
}
