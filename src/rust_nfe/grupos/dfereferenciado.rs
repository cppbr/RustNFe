// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Default)]
pub struct DfeReferenciado {
    chaveacesso: String,
    nitem: i32,
}

impl DfeReferenciado {
    pub fn clear(&mut self) {
        *self = Self::default();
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
}
