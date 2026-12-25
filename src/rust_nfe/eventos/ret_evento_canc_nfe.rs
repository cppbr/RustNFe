// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::base::convdf::TpAmb;
use crate::convnf::TpEvento;
use crate::rust_nfe::RetEnvEvento;

/// Resultado de um pedido de cancelamento: os dados do lote e do único evento enviado.
#[derive(Debug, Clone, Default)]
pub struct RetEventoCancNFe {
    cstatlote: i32,
    xmotivolote: String,
    idlote: i32,
    xmllote: String,
    versao: String,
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
    xml: String,
}

impl RetEventoCancNFe {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Lote. Quando a SEFAZ recusa o lote, não há evento e `cstat()` permanece 0.
    pub fn cstatlote(&self) -> i32 {
        self.cstatlote
    }

    pub fn xmotivolote(&self) -> &str {
        &self.xmotivolote
    }

    pub fn idlote(&self) -> i32 {
        self.idlote
    }

    pub fn xmllote(&self) -> &str {
        &self.xmllote
    }

    /// Evento. A aceitação fiscal é indicada por get_cStat() igual a 135 ou 155.
    pub fn versao(&self) -> &str {
        &self.versao
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn tpamb(&self) -> TpAmb {
        self.tpamb
    }

    pub fn veraplic(&self) -> &str {
        &self.veraplic
    }

    pub fn corgao(&self) -> i32 {
        self.corgao
    }

    pub fn cstat(&self) -> i32 {
        self.cstat
    }

    pub fn xmotivo(&self) -> &str {
        &self.xmotivo
    }

    pub fn chnfe(&self) -> &str {
        &self.chnfe
    }

    pub fn tpevento(&self) -> TpEvento {
        self.tpevento
    }

    pub fn xevento(&self) -> &str {
        &self.xevento
    }

    pub fn nseqevento(&self) -> i32 {
        self.nseqevento
    }

    pub fn corgaoautor(&self) -> i32 {
        self.corgaoautor
    }

    pub fn cnpjdest(&self) -> &str {
        &self.cnpjdest
    }

    pub fn cpfdest(&self) -> &str {
        &self.cpfdest
    }

    pub fn emaildest(&self) -> &str {
        &self.emaildest
    }

    pub fn dhregevento(&self) -> Option<&str> {
        self.dhregevento.as_deref()
    }

    pub fn nprot(&self) -> &str {
        &self.nprot
    }

    /// procEventoNFe quando homologado; nos demais casos, o retEvento recebido.
    pub fn xml(&self) -> &str {
        &self.xml
    }

    pub(super) fn set_xml(&mut self, xml: impl Into<String>) {
        self.xml = xml.into();
    }

    pub(super) fn preencher(&mut self, lote: &RetEnvEvento, xml: String) {
        self.cstatlote = lote.cstat();
        self.xmotivolote = lote.xmotivo().into();
        self.idlote = lote.idlote();
        self.xmllote = xml;
        let Some(ret) = lote.retevento.value(0) else {
            return;
        };
        let inf = &ret.infevento;
        self.versao = ret.versao().into();
        self.id = inf.id().into();
        self.tpamb = inf.tpamb();
        self.veraplic = inf.veraplic().into();
        self.corgao = inf.corgao();
        self.cstat = inf.cstat();
        self.xmotivo = inf.xmotivo().into();
        self.chnfe = inf.chnfe().into();
        self.tpevento = inf.tpevento();
        self.xevento = inf.xevento().into();
        self.nseqevento = inf.nseqevento();
        self.corgaoautor = inf.corgaoautor();
        self.cnpjdest = inf.cnpjdest().into();
        self.cpfdest = inf.cpfdest().into();
        self.emaildest = inf.emaildest().into();
        self.dhregevento = inf.dhregevento().map(Into::into);
        self.nprot = inf.nprot().into();
        self.xml = ret.xml().into();
    }
}
