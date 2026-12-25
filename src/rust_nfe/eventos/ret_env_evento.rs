// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use std::{io, path::Path};

use crate::base::container::Container;
use crate::base::convdf::TpAmb;
use crate::base::utilitario::salvar_arquivo;
use crate::convnf::TpEvento;

#[derive(Debug, Clone, Default)]
pub struct InfEventoRet {
    id: String,
    tpamb: TpAmb,
    veraplic: String,
    corgao: i32,
    cstat: i32,
    xmotivo: String,
    chnfe: String,
    tpevento: TpEvento,
    xevento: String,
    nseqevento: i32,
    corgaoautor: i32,
    cnpjdest: String,
    cpfdest: String,
    emaildest: String,
    dhregevento: Option<String>,
    nprot: String,
    chnfepend: Vec<String>,
    dhrecbto: Option<String>,
    cuf: i32,
}

impl InfEventoRet {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn set_id(&mut self, id: impl Into<String>) {
        self.id = id.into();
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

    pub fn corgao(&self) -> i32 {
        self.corgao
    }

    pub fn set_corgao(&mut self, corgao: i32) {
        self.corgao = corgao;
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

    pub fn chnfe(&self) -> &str {
        &self.chnfe
    }

    pub fn set_chnfe(&mut self, chnfe: impl Into<String>) {
        self.chnfe = chnfe.into();
    }

    pub fn tpevento(&self) -> TpEvento {
        self.tpevento
    }

    pub fn set_tpevento(&mut self, tpevento: TpEvento) {
        self.tpevento = tpevento;
    }

    pub fn xevento(&self) -> &str {
        &self.xevento
    }

    pub fn set_xevento(&mut self, xevento: impl Into<String>) {
        self.xevento = xevento.into();
    }

    pub fn nseqevento(&self) -> i32 {
        self.nseqevento
    }

    pub fn set_nseqevento(&mut self, nseqevento: i32) {
        self.nseqevento = nseqevento;
    }

    pub fn corgaoautor(&self) -> i32 {
        self.corgaoautor
    }

    pub fn set_corgaoautor(&mut self, corgaoautor: i32) {
        self.corgaoautor = corgaoautor;
    }

    pub fn cnpjdest(&self) -> &str {
        &self.cnpjdest
    }

    pub fn set_cnpjdest(&mut self, cnpjdest: impl Into<String>) {
        self.cnpjdest = cnpjdest.into();
    }

    pub fn cpfdest(&self) -> &str {
        &self.cpfdest
    }

    pub fn set_cpfdest(&mut self, cpfdest: impl Into<String>) {
        self.cpfdest = cpfdest.into();
    }

    pub fn emaildest(&self) -> &str {
        &self.emaildest
    }

    pub fn set_emaildest(&mut self, emaildest: impl Into<String>) {
        self.emaildest = emaildest.into();
    }

    pub fn dhregevento(&self) -> Option<&str> {
        self.dhregevento.as_deref()
    }

    pub fn set_dhregevento(&mut self, dhregevento: Option<String>) {
        self.dhregevento = dhregevento;
    }

    pub fn nprot(&self) -> &str {
        &self.nprot
    }

    pub fn set_nprot(&mut self, nprot: impl Into<String>) {
        self.nprot = nprot.into();
    }

    pub fn chnfepend(&self) -> &[String] {
        &self.chnfepend
    }

    pub fn set_chnfepend(&mut self, chnfepend: Vec<String>) {
        self.chnfepend = chnfepend;
    }

    pub fn add_chnfepend(&mut self, ch_nfe_pend: impl Into<String>) {
        self.chnfepend.push(ch_nfe_pend.into());
    }

    pub fn dhrecbto(&self) -> Option<&str> {
        self.dhrecbto.as_deref()
    }

    pub fn set_dhrecbto(&mut self, dhrecbto: Option<String>) {
        self.dhrecbto = dhrecbto;
    }

    pub fn cuf(&self) -> i32 {
        self.cuf
    }

    pub fn set_cuf(&mut self, cuf: i32) {
        self.cuf = cuf;
    }
}

#[derive(Debug, Clone, Default)]
pub struct RetEvento {
    pub infevento: InfEventoRet,
    versao: String,
    // xml completo
    xml: String,
}

impl RetEvento {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn versao(&self) -> &str {
        &self.versao
    }

    pub fn set_versao(&mut self, versao: impl Into<String>) {
        self.versao = versao.into();
    }

    pub fn xml(&self) -> &str {
        &self.xml
    }

    pub fn set_xml(&mut self, xml: impl Into<String>) {
        self.xml = xml.into();
    }

    /// Grava o XML. Sem nome, usa o Id retornado seguido de `-procEventoNFe`.
    pub fn salvar_xml(&self, pasta: impl AsRef<Path>, nome: &str) -> io::Result<()> {
        let padrao = format!("{}-procEventoNFe", self.infevento.id());
        let nome = if nome.is_empty() { &padrao } else { nome };
        salvar_arquivo(pasta, nome, ".xml", self.xml.as_bytes())
    }
}

#[derive(Debug, Clone, Default)]
pub struct RetEnvEvento {
    pub retevento: Container<RetEvento>,
    versao: String,
    idlote: i32,
    tpamb: TpAmb,
    veraplic: String,
    corgao: i32,
    cstat: i32,
    xmotivo: String,
}

impl RetEnvEvento {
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

    pub fn idlote(&self) -> i32 {
        self.idlote
    }

    pub fn set_idlote(&mut self, idlote: i32) {
        self.idlote = idlote;
    }

    pub fn veraplic(&self) -> &str {
        &self.veraplic
    }

    pub fn set_veraplic(&mut self, veraplic: impl Into<String>) {
        self.veraplic = veraplic.into();
    }

    pub fn corgao(&self) -> i32 {
        self.corgao
    }

    pub fn set_corgao(&mut self, corgao: i32) {
        self.corgao = corgao;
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
}
