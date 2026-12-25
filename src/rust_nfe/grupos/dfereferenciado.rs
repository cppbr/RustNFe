// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::convnf::IndRefPerda;

/// VC01 - Referenciamento de item de outro DF-e (NT 2025.002)
#[derive(Debug, Clone, Default)]
pub struct DfeReferenciado {
    chaveacesso: String,
    nitem: i32,
    // VC04
    indrefperda: IndRefPerda,
}

impl DfeReferenciado {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.chaveacesso.is_empty() && self.nitem == 0 && self.indrefperda == IndRefPerda::None
    }

    pub fn chaveacesso(&self) -> &str {
        &self.chaveacesso
    }

    pub fn set_chaveacesso(&mut self, chaveacesso: impl Into<String>) {
        self.chaveacesso = chaveacesso.into();
    }

    pub fn nitem(&self) -> i32 {
        self.nitem
    }

    pub fn set_nitem(&mut self, nitem: i32) {
        self.nitem = nitem;
    }

    pub fn indrefperda(&self) -> IndRefPerda {
        self.indrefperda
    }

    pub fn set_indrefperda(&mut self, indrefperda: IndRefPerda) {
        self.indrefperda = indrefperda;
    }
}
