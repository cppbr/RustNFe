// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::base::convdf::TpAmb;

#[derive(Debug, Clone, Default)]
pub struct RetConsStatServ {
    versao: String,
    tpamb: TpAmb,
    veraplic: String,
    cstat: i32,
    xmotivo: String,
    cuf: i32,
    dhrecbto: Option<String>,
    tmed: i32,
    dhretorno: Option<String>,
    xobs: String,
}

impl RetConsStatServ {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn versao(&self) -> &str {
        &self.versao
    }

    pub fn set_versao(&mut self, versao: impl Into<String>) {
        self.versao = versao.into();
    }

    pub fn tpamb(&self) -> TpAmb {
        self.tpamb
    }

    pub fn set_tpamb(&mut self, tpamb: TpAmb) {
        self.tpamb = tpamb;
    }

    pub fn veraplic(&self) -> &str {
        &self.veraplic
    }

    pub fn set_veraplic(&mut self, veraplic: impl Into<String>) {
        self.veraplic = veraplic.into();
    }

    pub fn cstat(&self) -> i32 {
        self.cstat
    }

    pub fn set_cstat(&mut self, cstat: i32) {
        self.cstat = cstat;
    }

    pub fn xmotivo(&self) -> &str {
        &self.xmotivo
    }

    pub fn set_xmotivo(&mut self, xmotivo: impl Into<String>) {
        self.xmotivo = xmotivo.into();
    }

    pub fn cuf(&self) -> i32 {
        self.cuf
    }

    pub fn set_cuf(&mut self, cuf: i32) {
        self.cuf = cuf;
    }

    pub fn dhrecbto(&self) -> Option<&str> {
        self.dhrecbto.as_deref()
    }

    pub fn set_dhrecbto(&mut self, dhrecbto: Option<String>) {
        self.dhrecbto = dhrecbto;
    }

    pub fn tmed(&self) -> i32 {
        self.tmed
    }

    pub fn set_tmed(&mut self, tmed: i32) {
        self.tmed = tmed;
    }

    pub fn dhretorno(&self) -> Option<&str> {
        self.dhretorno.as_deref()
    }

    pub fn set_dhretorno(&mut self, dhretorno: Option<String>) {
        self.dhretorno = dhretorno;
    }

    pub fn xobs(&self) -> &str {
        &self.xobs
    }

    pub fn set_xobs(&mut self, xobs: impl Into<String>) {
        self.xobs = xobs.into();
    }
}
