// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use std::{io, path::Path};

use crate::base::convdf::{TpAmb, str_to_tp_amb};
use crate::base::utilitario::{ler_data, para_int, salvar_arquivo};
use crate::base::xml::XmlLeitor;

/// Mensagem complementar que acompanha o protocolo.
#[derive(Debug, Clone, Default)]
pub struct MensagemSefaz {
    codigo: String,
    texto: String,
}

impl MensagemSefaz {
    pub fn codigo(&self) -> &str {
        &self.codigo
    }

    pub fn set_codigo(&mut self, codigo: impl Into<String>) {
        self.codigo = codigo.into();
    }

    pub fn texto(&self) -> &str {
        &self.texto
    }

    pub fn set_texto(&mut self, texto: impl Into<String>) {
        self.texto = texto.into();
    }
}

/// Protocolo de autorização ou processamento da NF-e.
#[derive(Debug, Clone, Default)]
pub struct ProtNFe {
    versao: String,
    id: String,
    tpamb: TpAmb,
    veraplic: String,
    chnfe: String,
    dhrecbto: Option<String>,
    nprot: String,
    digval: String,
    cstat: i32,
    xmotivo: String,
    mensagens: Vec<MensagemSefaz>,
    xml: String,
}

impl ProtNFe {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn mensagens(&self) -> &[MensagemSefaz] {
        &self.mensagens
    }

    pub fn versao(&self) -> &str {
        &self.versao
    }

    pub fn set_versao(&mut self, versao: impl Into<String>) {
        self.versao = versao.into();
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

    pub fn chnfe(&self) -> &str {
        &self.chnfe
    }

    pub fn set_chnfe(&mut self, chnfe: impl Into<String>) {
        self.chnfe = chnfe.into();
    }

    pub fn dhrecbto(&self) -> Option<&str> {
        self.dhrecbto.as_deref()
    }

    pub fn set_dhrecbto(&mut self, dhrecbto: Option<String>) {
        self.dhrecbto = dhrecbto;
    }

    pub fn nprot(&self) -> &str {
        &self.nprot
    }

    pub fn set_nprot(&mut self, nprot: impl Into<String>) {
        self.nprot = nprot.into();
    }

    pub fn digval(&self) -> &str {
        &self.digval
    }

    pub fn set_digval(&mut self, digval: impl Into<String>) {
        self.digval = digval.into();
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

    pub fn xml(&self) -> &str {
        &self.xml
    }

    pub fn set_xml(&mut self, xml: impl Into<String>) {
        self.xml = xml.into();
    }

    pub fn cmsg(&self) -> i32 {
        self.mensagens
            .last()
            .and_then(|mensagem| mensagem.codigo().trim().parse().ok())
            .unwrap_or_default()
    }

    pub fn set_cmsg(&mut self, cmsg: i32) {
        let codigo = if cmsg == 0 {
            String::new()
        } else {
            cmsg.to_string()
        };
        self.ultima_mensagem_mut().set_codigo(codigo);
    }

    pub fn xmsg(&self) -> &str {
        self.mensagens.last().map_or("", MensagemSefaz::texto)
    }

    pub fn set_xmsg(&mut self, xmsg: impl Into<String>) {
        self.ultima_mensagem_mut().set_texto(xmsg);
    }

    /// Grava o XML. Sem nome, usa a chave de acesso seguida de `-nfe`.
    pub fn salvar_xml(&self, pasta: impl AsRef<Path>, nome: &str) -> io::Result<()> {
        let padrao = format!("{}-nfe", self.chnfe);
        let nome = if nome.is_empty() { &padrao } else { nome };
        salvar_arquivo(pasta, nome, ".xml", self.xml.as_bytes())
    }

    /// Lê o grupo com o leitor posicionado na abertura de `protNFe`.
    pub(crate) fn ler_xml(&mut self, xml: &mut XmlLeitor) {
        self.clear();
        self.set_versao(xml.atributo("versao"));
        while xml.proximo_inicio() {
            if xml.nome() != "infProt" {
                xml.pular();
                continue;
            }
            self.set_id(xml.atributo("Id"));
            let mut codigo = String::new();
            while xml.proximo_inicio() {
                match xml.nome() {
                    "tpAmb" => self.set_tpamb(str_to_tp_amb(&xml.ler_texto())),
                    "verAplic" => self.set_veraplic(xml.ler_texto()),
                    "chNFe" => self.set_chnfe(xml.ler_texto()),
                    "dhRecbto" => self.set_dhrecbto(ler_data(&xml.ler_texto())),
                    "nProt" => self.set_nprot(xml.ler_texto()),
                    "digVal" => self.set_digval(xml.ler_texto()),
                    "cStat" => self.set_cstat(para_int(&xml.ler_texto())),
                    "xMotivo" => self.set_xmotivo(xml.ler_texto()),
                    "cMsg" => codigo = xml.ler_texto(),
                    "xMsg" => self.mensagens.push(MensagemSefaz {
                        codigo: std::mem::take(&mut codigo),
                        texto: xml.ler_texto(),
                    }),
                    _ => xml.pular(),
                }
            }
        }
    }

    fn ultima_mensagem_mut(&mut self) -> &mut MensagemSefaz {
        if self.mensagens.is_empty() {
            self.mensagens.push(MensagemSefaz::default());
        }
        let indice = self.mensagens.len() - 1;
        &mut self.mensagens[indice]
    }
}
