// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::base::container::Container;
use crate::base::convdf::TpAmb;
use crate::base::utilitario::{left, para_f64, para_int};
use crate::convnf::{
    TpAutor, TpAutorizacao, TpEvento, TpMotivo, TpNF, descricao_evento_rtc, tp_evento_to_str,
    usa_autorizador_da_nota,
};
use crate::rust_nfe::{DetEventoRTC, DetPag};

use crate::base::xml::XmlLeitor;

#[derive(Debug, Clone, Default)]
pub struct AutXMLAtor {
    cnpj: String,
    cpf: String,
}

impl AutXMLAtor {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn cnpj(&self) -> &str {
        &self.cnpj
    }

    pub fn set_cnpj(&mut self, cnpj: impl Into<String>) {
        self.cnpj = cnpj.into();
    }

    pub fn cpf(&self) -> &str {
        &self.cpf
    }

    pub fn set_cpf(&mut self, cpf: impl Into<String>) {
        self.cpf = cpf.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct ItemPedProrrog {
    numitem: i32,
    qtdeitem: f64,
}

impl ItemPedProrrog {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn numitem(&self) -> i32 {
        self.numitem
    }

    pub fn set_numitem(&mut self, numitem: i32) {
        self.numitem = numitem;
    }

    pub fn qtdeitem(&self) -> f64 {
        self.qtdeitem
    }

    pub fn set_qtdeitem(&mut self, qtdeitem: f64) {
        self.qtdeitem = qtdeitem;
    }
}

/// Respostas do Fisco (NT 2015.001). Os códigos são os do leiaute.
#[derive(Debug, Clone, Default)]
pub struct ItemRespPedido {
    numitem: i32,
    statpedido: i32,
    juststatus: i32,
    juststaoutra: String,
}

impl ItemRespPedido {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn numitem(&self) -> i32 {
        self.numitem
    }

    pub fn set_numitem(&mut self, valor: i32) {
        self.numitem = valor;
    }

    pub fn statpedido(&self) -> i32 {
        self.statpedido
    }

    pub fn set_statpedido(&mut self, valor: i32) {
        self.statpedido = valor;
    }

    pub fn juststatus(&self) -> i32 {
        self.juststatus
    }

    pub fn set_juststatus(&mut self, valor: i32) {
        self.juststatus = valor;
    }

    pub fn juststaoutra(&self) -> &str {
        &self.juststaoutra
    }

    pub fn set_juststaoutra(&mut self, valor: impl Into<String>) {
        self.juststaoutra = valor.into();
    }
}

#[derive(Debug, Clone)]
pub struct RespPedido {
    pub itempedido: Container<ItemRespPedido>,
    // -1: não informado; 0: após o prazo; 1: dentro do prazo.
    statprazo: i32,
}

impl Default for RespPedido {
    fn default() -> Self {
        Self {
            itempedido: Default::default(),
            statprazo: -1,
        }
    }
}

impl RespPedido {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn statprazo(&self) -> i32 {
        self.statprazo
    }

    pub fn set_statprazo(&mut self, valor: i32) {
        self.statprazo = valor;
    }
}

#[derive(Debug, Clone, Default)]
pub struct RespCancPedido {
    statcancpedido: i32,
    juststatus: i32,
    juststaoutra: String,
}

impl RespCancPedido {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn statcancpedido(&self) -> i32 {
        self.statcancpedido
    }

    pub fn set_statcancpedido(&mut self, valor: i32) {
        self.statcancpedido = valor;
    }

    pub fn juststatus(&self) -> i32 {
        self.juststatus
    }

    pub fn set_juststatus(&mut self, valor: i32) {
        self.juststatus = valor;
    }

    pub fn juststaoutra(&self) -> &str {
        &self.juststaoutra
    }

    pub fn set_juststaoutra(&mut self, valor: impl Into<String>) {
        self.juststaoutra = valor.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct DestEPEC {
    uf: i32,
    cnpj: String,
    cpf: String,
    idestrangeiro: String,
    ie: String,
}

impl DestEPEC {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn uf(&self) -> i32 {
        self.uf
    }

    /// Código IBGE da UF ou 99 para o exterior.
    pub fn set_uf(&mut self, uf: i32) {
        self.uf = uf;
    }

    pub fn cnpj(&self) -> &str {
        &self.cnpj
    }

    pub fn set_cnpj(&mut self, cnpj: impl Into<String>) {
        self.cnpj = cnpj.into();
    }

    pub fn cpf(&self) -> &str {
        &self.cpf
    }

    pub fn set_cpf(&mut self, cpf: impl Into<String>) {
        self.cpf = cpf.into();
    }

    pub fn idestrangeiro(&self) -> &str {
        &self.idestrangeiro
    }

    pub fn set_idestrangeiro(&mut self, idestrangeiro: impl Into<String>) {
        self.idestrangeiro = idestrangeiro.into();
    }

    pub fn ie(&self) -> &str {
        &self.ie
    }

    pub fn set_ie(&mut self, ie: impl Into<String>) {
        self.ie = ie.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct DetEvento {
    pub dest: DestEPEC,
    pub itempedido: Container<ItemPedProrrog>,
    pub autxml: AutXMLAtor,
    pub detpag: Container<DetPag>,
    pub resppedido: RespPedido,
    pub respcancpedido: RespCancPedido,
    pub rtc: DetEventoRTC,
    idpedidocancelado: String,
    idpedido: String,
    versao: String,
    descevento: String,
    corgaoautor: i32,
    tpautor: TpAutor,
    veraplic: String,
    nprot: String,
    xjust: String,
    chnferef: String,
    xcorrecao: String,
    xconduso: String,
    dhemi: Option<String>,
    tpnf: TpNF,
    ie: String,
    vnf: f64,
    vicms: f64,
    vst: f64,
    tpautorizacao: TpAutorizacao,
    dhentrega: Option<String>,
    ndoc: String,
    xnome: String,
    latgps: String,
    longgps: String,
    hashcomprovante: String,
    dhhashcomprovante: Option<String>,
    nprotevento: String,
    dhtentativaentrega: Option<String>,
    ntentativa: i32,
    tpmotivo: TpMotivo,
    xjustmotivo: String,
    hashtentativaentrega: String,
    dhhashtentativaentrega: Option<String>,
}

impl DetEvento {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn versao(&self) -> &str {
        &self.versao
    }

    pub fn set_versao(&mut self, versao: impl Into<String>) {
        self.versao = versao.into();
    }

    pub fn descevento(&self) -> &str {
        &self.descevento
    }

    pub fn set_descevento(&mut self, descevento: impl Into<String>) {
        self.descevento = descevento.into();
    }

    pub fn corgaoautor(&self) -> i32 {
        self.corgaoautor
    }

    pub fn set_corgaoautor(&mut self, corgaoautor: i32) {
        self.corgaoautor = corgaoautor;
    }

    pub fn tpautor(&self) -> TpAutor {
        self.tpautor
    }

    pub fn set_tpautor(&mut self, tpautor: TpAutor) {
        self.tpautor = tpautor;
    }

    pub fn veraplic(&self) -> &str {
        &self.veraplic
    }

    pub fn set_veraplic(&mut self, veraplic: impl Into<String>) {
        self.veraplic = veraplic.into();
    }

    pub fn nprot(&self) -> &str {
        &self.nprot
    }

    pub fn set_nprot(&mut self, nprot: impl Into<String>) {
        self.nprot = nprot.into();
    }

    pub fn idpedidocancelado(&self) -> &str {
        &self.idpedidocancelado
    }

    pub fn set_idpedidocancelado(&mut self, valor: impl Into<String>) {
        self.idpedidocancelado = valor.into();
    }

    pub fn idpedido(&self) -> &str {
        &self.idpedido
    }

    pub fn set_idpedido(&mut self, valor: impl Into<String>) {
        self.idpedido = valor.into();
    }

    pub fn xjust(&self) -> &str {
        &self.xjust
    }

    pub fn set_xjust(&mut self, xjust: impl Into<String>) {
        self.xjust = xjust.into();
    }

    pub fn chnferef(&self) -> &str {
        &self.chnferef
    }

    pub fn set_chnferef(&mut self, chnferef: impl Into<String>) {
        self.chnferef = chnferef.into();
    }

    pub fn xcorrecao(&self) -> &str {
        &self.xcorrecao
    }

    pub fn set_xcorrecao(&mut self, xcorrecao: impl Into<String>) {
        self.xcorrecao = xcorrecao.into();
    }

    pub fn xconduso(&self) -> &str {
        &self.xconduso
    }

    pub fn set_xconduso(&mut self, xconduso: impl Into<String>) {
        self.xconduso = xconduso.into();
    }

    pub fn dhemi(&self) -> Option<&str> {
        self.dhemi.as_deref()
    }

    pub fn set_dhemi(&mut self, dhemi: Option<String>) {
        self.dhemi = dhemi;
    }

    pub fn tpnf(&self) -> TpNF {
        self.tpnf
    }

    pub fn set_tpnf(&mut self, tpnf: TpNF) {
        self.tpnf = tpnf;
    }

    pub fn ie(&self) -> &str {
        &self.ie
    }

    pub fn set_ie(&mut self, ie: impl Into<String>) {
        self.ie = ie.into();
    }

    pub fn vnf(&self) -> f64 {
        self.vnf
    }

    pub fn set_vnf(&mut self, vnf: f64) {
        self.vnf = vnf;
    }

    pub fn vicms(&self) -> f64 {
        self.vicms
    }

    pub fn set_vicms(&mut self, vicms: f64) {
        self.vicms = vicms;
    }

    pub fn vst(&self) -> f64 {
        self.vst
    }

    pub fn set_vst(&mut self, vst: f64) {
        self.vst = vst;
    }

    pub fn tpautorizacao(&self) -> TpAutorizacao {
        self.tpautorizacao
    }

    pub fn set_tpautorizacao(&mut self, tpautorizacao: TpAutorizacao) {
        self.tpautorizacao = tpautorizacao;
    }

    pub fn dhentrega(&self) -> Option<&str> {
        self.dhentrega.as_deref()
    }

    pub fn set_dhentrega(&mut self, dhentrega: Option<String>) {
        self.dhentrega = dhentrega;
    }

    pub fn ndoc(&self) -> &str {
        &self.ndoc
    }

    pub fn set_ndoc(&mut self, ndoc: impl Into<String>) {
        self.ndoc = ndoc.into();
    }

    pub fn xnome(&self) -> &str {
        &self.xnome
    }

    pub fn set_xnome(&mut self, xnome: impl Into<String>) {
        self.xnome = xnome.into();
    }

    pub fn latgps(&self) -> &str {
        &self.latgps
    }

    pub fn set_latgps(&mut self, latgps: impl Into<String>) {
        self.latgps = latgps.into();
    }

    pub fn longgps(&self) -> &str {
        &self.longgps
    }

    pub fn set_longgps(&mut self, longgps: impl Into<String>) {
        self.longgps = longgps.into();
    }

    pub fn hashcomprovante(&self) -> &str {
        &self.hashcomprovante
    }

    pub fn set_hashcomprovante(&mut self, hashcomprovante: impl Into<String>) {
        self.hashcomprovante = hashcomprovante.into();
    }

    pub fn dhhashcomprovante(&self) -> Option<&str> {
        self.dhhashcomprovante.as_deref()
    }

    pub fn set_dhhashcomprovante(&mut self, dhhashcomprovante: Option<String>) {
        self.dhhashcomprovante = dhhashcomprovante;
    }

    pub fn nprotevento(&self) -> &str {
        &self.nprotevento
    }

    pub fn set_nprotevento(&mut self, nprotevento: impl Into<String>) {
        self.nprotevento = nprotevento.into();
    }

    pub fn dhtentativaentrega(&self) -> Option<&str> {
        self.dhtentativaentrega.as_deref()
    }

    pub fn set_dhtentativaentrega(&mut self, dhtentativaentrega: Option<String>) {
        self.dhtentativaentrega = dhtentativaentrega;
    }

    pub fn ntentativa(&self) -> i32 {
        self.ntentativa
    }

    pub fn set_ntentativa(&mut self, ntentativa: i32) {
        self.ntentativa = ntentativa;
    }

    pub fn tpmotivo(&self) -> TpMotivo {
        self.tpmotivo
    }

    pub fn set_tpmotivo(&mut self, tpmotivo: TpMotivo) {
        self.tpmotivo = tpmotivo;
    }

    pub fn xjustmotivo(&self) -> &str {
        &self.xjustmotivo
    }

    pub fn set_xjustmotivo(&mut self, xjustmotivo: impl Into<String>) {
        self.xjustmotivo = xjustmotivo.into();
    }

    pub fn hashtentativaentrega(&self) -> &str {
        &self.hashtentativaentrega
    }

    pub fn set_hashtentativaentrega(&mut self, hashtentativaentrega: impl Into<String>) {
        self.hashtentativaentrega = hashtentativaentrega.into();
    }

    pub fn dhhashtentativaentrega(&self) -> Option<&str> {
        self.dhhashtentativaentrega.as_deref()
    }

    pub fn set_dhhashtentativaentrega(&mut self, dhhashtentativaentrega: Option<String>) {
        self.dhhashtentativaentrega = dhhashtentativaentrega;
    }

    pub(crate) fn ler_prorrogacao(&mut self, xml: &mut XmlLeitor) -> bool {
        if xml.nome() == "idPedidoCancelado" {
            self.set_idpedidocancelado(xml.ler_texto());
        } else if xml.nome() == "idPedido" {
            self.set_idpedido(xml.ler_texto());
        } else if xml.nome() == "itemPedido" {
            self.itempedido
                .obj
                .set_numitem(para_int(&xml.atributo("numItem")));
            while xml.proximo_inicio() {
                if xml.nome() == "qtdeItem" {
                    self.itempedido.obj.set_qtdeitem(para_f64(&xml.ler_texto()));
                } else {
                    xml.pular();
                }
            }
            self.itempedido.add();
        } else if xml.nome() == "respPedido" {
            self.resppedido.clear();
            while xml.proximo_inicio() {
                if xml.nome() == "statPrazo" {
                    self.resppedido.set_statprazo(para_int(&xml.ler_texto()));
                } else if xml.nome() == "itemPedido" {
                    let item = &mut self.resppedido.itempedido.obj;
                    item.set_numitem(para_int(&xml.atributo("numItem")));
                    while xml.proximo_inicio() {
                        if xml.nome() == "statPedido" {
                            item.set_statpedido(para_int(&xml.ler_texto()));
                        } else if xml.nome() == "justStatus" {
                            item.set_juststatus(para_int(&xml.ler_texto()));
                        } else if xml.nome() == "justStaOutra" {
                            item.set_juststaoutra(xml.ler_texto());
                        } else {
                            xml.pular();
                        }
                    }
                    self.resppedido.itempedido.add();
                } else {
                    xml.pular();
                }
            }
        } else if xml.nome() == "respCancPedido" {
            self.respcancpedido.clear();
            while xml.proximo_inicio() {
                if xml.nome() == "statCancPedido" {
                    self.respcancpedido
                        .set_statcancpedido(para_int(&xml.ler_texto()));
                } else if xml.nome() == "justStatus" {
                    self.respcancpedido
                        .set_juststatus(para_int(&xml.ler_texto()));
                } else if xml.nome() == "justStaOutra" {
                    self.respcancpedido.set_juststaoutra(xml.ler_texto());
                } else {
                    xml.pular();
                }
            }
        } else {
            return false;
        }
        true
    }
}

#[derive(Debug, Clone, Default)]
pub struct InfEvento {
    pub detevento: DetEvento,
    id: String,
    corgao: i32,
    tpamb: TpAmb,
    cnpj: String,
    cpf: String,
    chnfe: String,
    dhevento: Option<String>,
    tpevento: TpEvento,
    nseqevento: i32,
    verevento: String,
}

impl InfEvento {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn set_id(&mut self, id: impl Into<String>) {
        self.id = id.into();
    }

    pub fn corgao(&self) -> i32 {
        self.corgao
    }

    pub fn set_corgao(&mut self, corgao: i32) {
        self.corgao = corgao;
    }

    pub fn tpamb(&self) -> TpAmb {
        self.tpamb
    }

    pub fn set_tpamb(&mut self, tpamb: TpAmb) {
        self.tpamb = tpamb;
    }

    pub fn cnpj(&self) -> &str {
        &self.cnpj
    }

    pub fn set_cnpj(&mut self, cnpj: impl Into<String>) {
        self.cnpj = cnpj.into();
    }

    pub fn cpf(&self) -> &str {
        &self.cpf
    }

    pub fn set_cpf(&mut self, cpf: impl Into<String>) {
        self.cpf = cpf.into();
    }

    pub fn chnfe(&self) -> &str {
        &self.chnfe
    }

    pub fn set_chnfe(&mut self, chnfe: impl Into<String>) {
        self.chnfe = chnfe.into();
    }

    pub fn dhevento(&self) -> Option<&str> {
        self.dhevento.as_deref()
    }

    pub fn set_dhevento(&mut self, dhevento: Option<String>) {
        self.dhevento = dhevento;
    }

    pub fn tpevento(&self) -> TpEvento {
        self.tpevento
    }

    pub fn set_tpevento(&mut self, tpevento: TpEvento) {
        self.tpevento = tpevento;
    }

    pub fn nseqevento(&self) -> i32 {
        self.nseqevento
    }

    pub fn set_nseqevento(&mut self, nseqevento: i32) {
        self.nseqevento = nseqevento;
    }

    pub fn verevento(&self) -> &str {
        &self.verevento
    }

    pub fn set_verevento(&mut self, verevento: impl Into<String>) {
        self.verevento = verevento.into();
    }

    /// Texto de `descEvento` para os eventos da RTC. Vazio nos demais.
    pub(crate) fn descricao_rtc(&self) -> &'static str {
        // A NT 2026.011 muda "em Operação de Sucessão" para "em Operações de Sucessão". O XSD
        // aceita só o texto vigente: muda no teste em 08/03/2027 e na produção em 05/04/2027.
        let inicio = if self.tpamb == TpAmb::Producao {
            "2027-04-05"
        } else {
            "2027-03-08"
        };
        if left(self.dhevento().unwrap_or_default(), 10) >= inicio {
            match self.tpevento {
                TpEvento::ManifestacaoTransferenciaIBS => {
                    return "Manifestação sobre Pedido de Transferência de Crédito de IBS em Operações de Sucessão";
                }
                TpEvento::ManifestacaoTransferenciaCBS => {
                    return "Manifestação sobre Pedido de Transferência de Crédito de CBS em Operações de Sucessão";
                }
                _ => {}
            }
        }
        descricao_evento_rtc(self.tpevento)
    }

    /// O evento, ou o evento que ele cancela, é do tipo informado.
    fn trata_de(&self, tipo: TpEvento) -> bool {
        self.tpevento == tipo
            || (self.tpevento == TpEvento::CancelamentoEvento
                && self.detevento.rtc.tpeventoaut() == tipo)
    }

    /// O evento da RTC é recebido pelo autorizador da nota, e não pela SVRS.
    pub(crate) fn usa_autorizador_da_nota(&self) -> bool {
        usa_autorizador_da_nota(self.tpevento, self.detevento.rtc.tpeventoaut())
    }

    /// O evento da RTC também se aplica à NFC-e.
    pub(crate) fn rtc_aceita_nfce(&self) -> bool {
        self.usa_autorizador_da_nota()
            || self.trata_de(TpEvento::EstornoCreditoAtividadeAutomatico)
            || matches!(
                self.tpevento,
                TpEvento::CreditoAtividadeAdquirente | TpEvento::EstornoCreditoAtividadeSolicitacao
            )
    }

    /// O evento da RTC é recebido pelo Ambiente Nacional.
    pub(crate) fn rtc_ambiente_nacional(&self) -> bool {
        self.trata_de(TpEvento::CreditoCBSDevolucao)
    }

    /// `Id` do evento: `ID`, tipo, chave e sequência com dois dígitos.
    pub(crate) fn compor_id(&self) -> String {
        format!(
            "ID{}{}{:02}",
            tp_evento_to_str(self.tpevento),
            self.chnfe,
            self.nseqevento
        )
    }
}
