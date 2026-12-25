// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use std::{io, path::Path};

use crate::base::container::Container;
use crate::base::convdf::TpAmb;
use crate::base::utilitario::salvar_arquivo;
use crate::rust_nfe::{InfEventoRet, ProtNFe, RetEvento, TEvento};

#[derive(Debug, Clone, Default)]
pub struct RetCancNFe {
    pub infcanc: InfEventoRet,
    versao: String,
}

impl RetCancNFe {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn versao(&self) -> &str {
        &self.versao
    }

    pub fn set_versao(&mut self, versao: impl Into<String>) {
        self.versao = versao.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct ProcEventoNFe {
    pub evento: TEvento,
    pub retevento: RetEvento,
    versao: String,
}

impl ProcEventoNFe {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn versao(&self) -> &str {
        &self.versao
    }

    pub fn set_versao(&mut self, versao: impl Into<String>) {
        self.versao = versao.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct RetConsSitNFe {
    pub protnfe: ProtNFe,
    pub retcancnfe: RetCancNFe,
    pub proceventonfe: Container<ProcEventoNFe>,
    versao: String,
    id: String,
    tpamb: TpAmb,
    veraplic: String,
    cstat: i32,
    xmotivo: String,
    cuf: i32,
    dhrecbto: Option<String>,
    chnfe: String,
    xml: String,
}

impl RetConsSitNFe {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn set_id(&mut self, id: impl Into<String>) {
        self.id = id.into();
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

    pub fn chnfe(&self) -> &str {
        &self.chnfe
    }

    pub fn set_chnfe(&mut self, chnfe: impl Into<String>) {
        self.chnfe = chnfe.into();
    }

    pub fn xml(&self) -> &str {
        &self.xml
    }

    pub fn set_xml(&mut self, xml: impl Into<String>) {
        self.xml = xml.into();
    }

    /// Grava o XML do retorno. Sem nome, usa a chave de acesso seguida de `-consSitNFe`.
    pub fn salvar_xml(&self, pasta: impl AsRef<Path>, nome: &str) -> io::Result<()> {
        let padrao = format!("{}-consSitNFe", self.chnfe);
        let nome = if nome.is_empty() { &padrao } else { nome };
        salvar_arquivo(pasta, nome, ".xml", self.xml.as_bytes())
    }
}
