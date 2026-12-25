// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use base64::prelude::{BASE64_STANDARD, Engine};
use sha1::{Digest, Sha1};

#[derive(Debug, Clone, Default)]
pub struct InfRespTec {
    cnpj: String,
    xcontato: String,
    email: String,
    fone: String,
    idcsrt: i32,
    hashcsrt: String,
    csrt: String,
}

impl InfRespTec {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn cnpj(&self) -> &str {
        &self.cnpj
    }

    pub fn set_cnpj(&mut self, cnpj: impl Into<String>) {
        self.cnpj = cnpj.into();
    }

    pub fn xcontato(&self) -> &str {
        &self.xcontato
    }

    pub fn set_xcontato(&mut self, xcontato: impl Into<String>) {
        self.xcontato = xcontato.into();
    }

    pub fn email(&self) -> &str {
        &self.email
    }

    pub fn set_email(&mut self, email: impl Into<String>) {
        self.email = email.into();
    }

    pub fn fone(&self) -> &str {
        &self.fone
    }

    pub fn set_fone(&mut self, fone: impl Into<String>) {
        self.fone = fone.into();
    }

    pub fn idcsrt(&self) -> i32 {
        self.idcsrt
    }

    pub fn set_idcsrt(&mut self, idcsrt: i32) {
        self.idcsrt = idcsrt;
    }

    pub fn hashcsrt(&self) -> &str {
        &self.hashcsrt
    }

    pub fn set_hashcsrt(&mut self, hashcsrt: impl Into<String>) {
        self.hashcsrt = hashcsrt.into();
        self.csrt.clear();
    }

    pub fn set_csrt(&mut self, csrt: impl Into<String>) {
        self.csrt = csrt.into();
        self.hashcsrt.clear();
    }

    pub fn hash_csrt_para_chave(&self, chave: &str) -> String {
        if self.csrt.is_empty() {
            return self.hashcsrt.clone();
        }
        let resumo = Sha1::digest(format!("{}{chave}", self.csrt));
        BASE64_STANDARD.encode(resumo)
    }
}
