// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::{RefECF, RefNF, RefNFP};

#[derive(Debug, Clone, Default)]
pub struct NFRef {
    pub refnf: RefNF,
    pub refnfp: RefNFP,
    pub refecf: RefECF,
    refnfe: String,
    refnfesig: String,
    refcte: String,
}

impl NFRef {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn refnfe(&self) -> &str {
        &self.refnfe
    }

    pub fn set_refnfe(&mut self, refnfe: impl Into<String>) {
        self.refnfe = refnfe.into();
    }

    pub fn refnfesig(&self) -> &str {
        &self.refnfesig
    }

    pub fn set_refnfesig(&mut self, refnfesig: impl Into<String>) {
        self.refnfesig = refnfesig.into();
    }

    pub fn refcte(&self) -> &str {
        &self.refcte
    }

    pub fn set_refcte(&mut self, refcte: impl Into<String>) {
        self.refcte = refcte.into();
    }
}
