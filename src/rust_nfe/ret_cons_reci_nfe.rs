use super::ProtNFe;
use crate::base::container::Container;
use crate::base::convdf::TpAmb;

/// Retorno da consulta ao recibo de um lote de NF-e.
#[derive(Debug, Clone, Default)]
pub struct RetConsReciNFe {
    pub versao: String,
    pub tpamb: TpAmb,
    pub veraplic: String,
    pub nrec: String,
    pub cstat: i32,
    pub xmotivo: String,
    pub cuf: i32,
    /// Data e hora do recebimento no formato textual do XML.
    pub dhrecbto: Option<String>,
    pub cmsg: i32,
    pub xmsg: String,
    pub protnfe: Container<ProtNFe>,
}

impl RetConsReciNFe {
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

    pub fn nrec(&self) -> &str {
        &self.nrec
    }

    pub fn set_nrec(&mut self, nrec: impl Into<String>) {
        self.nrec = nrec.into();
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

    pub fn cmsg(&self) -> i32 {
        self.cmsg
    }

    pub fn set_cmsg(&mut self, cmsg: i32) {
        self.cmsg = cmsg;
    }

    pub fn xmsg(&self) -> &str {
        &self.xmsg
    }

    pub fn set_xmsg(&mut self, xmsg: impl Into<String>) {
        self.xmsg = xmsg.into();
    }
}
