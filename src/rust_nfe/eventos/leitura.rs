// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

//! Leitura dos eventos, usada nos retornos do envio, da consulta e da distribuição.

use crate::base::convdf::{str_to_tp_amb, str_to_uf, uf_to_int};
use crate::base::utilitario::{ler_data, para_f64, para_int};
use crate::base::xml::XmlLeitor;
use crate::convnf::{
    str_to_ind_pag, str_to_t_band, str_to_t_pag, str_to_tp_autor, str_to_tp_autorizacao,
    str_to_tp_evento, str_to_tp_motivo, str_to_tp_nf,
};
use crate::rust_nfe::{
    DetEvento, DetPag, InfEvento, InfEventoRet, ProcEventoNFe, RetEvento, TEvento,
};

/// Entrega o nome e o texto de cada campo da tag atual. Campos vazios são ignorados.
pub(super) fn ler_campos(xml: &mut XmlLeitor, mut campo: impl FnMut(&str, String)) {
    while xml.proximo_inicio() {
        let nome = xml.nome().to_string();
        if let Some(valor) = xml.valor() {
            campo(&nome, valor);
        }
    }
}

pub(super) fn ler_inf_evento_ret(xml: &mut XmlLeitor, inf: &mut InfEventoRet) {
    inf.set_id(xml.atributo("Id"));
    ler_campos(xml, |nome, valor| match nome {
        "tpAmb" => inf.set_tpamb(str_to_tp_amb(&valor)),
        "verAplic" => inf.set_veraplic(valor),
        "cOrgao" => inf.set_corgao(para_int(&valor)),
        "cStat" => inf.set_cstat(para_int(&valor)),
        "xMotivo" => inf.set_xmotivo(valor),
        "chNFe" => inf.set_chnfe(valor),
        "tpEvento" => inf.set_tpevento(str_to_tp_evento(&valor)),
        "xEvento" => inf.set_xevento(valor),
        "nSeqEvento" => inf.set_nseqevento(para_int(&valor)),
        "cOrgaoAutor" => inf.set_corgaoautor(para_int(&valor)),
        "CNPJDest" => inf.set_cnpjdest(valor),
        "CPFDest" => inf.set_cpfdest(valor),
        "emailDest" => inf.set_emaildest(valor),
        "dhRegEvento" => inf.set_dhregevento(ler_data(&valor)),
        "nProt" => inf.set_nprot(valor),
        "chNFePend" => inf.add_chnfepend(valor),
        "dhRecbto" => inf.set_dhrecbto(ler_data(&valor)),
        "cUF" => inf.set_cuf(para_int(&valor)),
        _ => {}
    });
}

pub(super) fn ler_ret_evento(xml: &mut XmlLeitor, ret: &mut RetEvento) {
    ret.set_versao(xml.atributo("versao"));
    while xml.proximo_inicio() {
        match xml.nome() {
            "infEvento" => ler_inf_evento_ret(xml, &mut ret.infevento),
            _ => xml.pular(),
        }
    }
}

pub(super) fn ler_evento(xml: &mut XmlLeitor, evento: &mut TEvento) {
    evento.set_versao(xml.atributo("versao"));
    while xml.proximo_inicio() {
        match xml.nome() {
            "infEvento" => ler_inf_evento(xml, &mut evento.infevento),
            _ => xml.pular(),
        }
    }
}

pub(super) fn ler_proc_evento(xml: &mut XmlLeitor) -> ProcEventoNFe {
    let mut proc = ProcEventoNFe::default();
    proc.set_versao(xml.atributo("versao"));
    while xml.proximo_inicio() {
        match xml.nome() {
            "evento" => ler_evento(xml, &mut proc.evento),
            "retEvento" => ler_ret_evento(xml, &mut proc.retevento),
            _ => xml.pular(),
        }
    }
    proc
}

fn ler_inf_evento(xml: &mut XmlLeitor, inf: &mut InfEvento) {
    inf.set_id(xml.atributo("Id"));
    while xml.proximo_inicio() {
        match xml.nome() {
            "cOrgao" => inf.set_corgao(para_int(&xml.ler_texto())),
            "tpAmb" => inf.set_tpamb(str_to_tp_amb(&xml.ler_texto())),
            "CNPJ" => inf.set_cnpj(xml.ler_texto()),
            "CPF" => inf.set_cpf(xml.ler_texto()),
            "chNFe" => inf.set_chnfe(xml.ler_texto()),
            "dhEvento" => inf.set_dhevento(ler_data(&xml.ler_texto())),
            "tpEvento" => inf.set_tpevento(str_to_tp_evento(&xml.ler_texto())),
            "nSeqEvento" => inf.set_nseqevento(para_int(&xml.ler_texto())),
            "verEvento" => inf.set_verevento(xml.ler_texto()),
            "detEvento" => ler_det_evento(xml, &mut inf.detevento),
            _ => xml.pular(),
        }
    }
}

/// Os grupos por item dos eventos da RTC enviados pelo contribuinte não são lidos, como na CppNFe.
fn ler_det_evento(xml: &mut XmlLeitor, det: &mut DetEvento) {
    det.set_versao(xml.atributo("versao"));
    while xml.proximo_inicio() {
        // Cada leitura consome o grupo inteiro quando o reconhece.
        if det.ler_prorrogacao(xml)
            || det.rtc.ler_tributacao_sn(xml)
            || det.rtc.ler_desembaraco(xml)
        {
            continue;
        }
        match xml.nome() {
            "descEvento" => det.set_descevento(xml.ler_texto()),
            "cOrgaoAutor" => det.set_corgaoautor(para_int(&xml.ler_texto())),
            "tpAutor" => det.set_tpautor(str_to_tp_autor(&xml.ler_texto())),
            "verAplic" => det.set_veraplic(xml.ler_texto()),
            "nProt" => det.set_nprot(xml.ler_texto()),
            "xJust" => det.set_xjust(xml.ler_texto()),
            "chNFeRef" => det.set_chnferef(xml.ler_texto()),
            "xCorrecao" => det.set_xcorrecao(xml.ler_texto()),
            "xCondUso" => det.set_xconduso(xml.ler_texto()),
            "dhEmi" => det.set_dhemi(ler_data(&xml.ler_texto())),
            "tpNF" => det.set_tpnf(str_to_tp_nf(&xml.ler_texto())),
            "IE" => det.set_ie(xml.ler_texto()),
            "vNF" => det.set_vnf(para_f64(&xml.ler_texto())),
            "vICMS" => det.set_vicms(para_f64(&xml.ler_texto())),
            "vST" => det.set_vst(para_f64(&xml.ler_texto())),
            "tpAutorizacao" => det.set_tpautorizacao(str_to_tp_autorizacao(&xml.ler_texto())),
            "dhEntrega" => det.set_dhentrega(ler_data(&xml.ler_texto())),
            "nDoc" => det.set_ndoc(xml.ler_texto()),
            "xNome" => det.set_xnome(xml.ler_texto()),
            "latGPS" => det.set_latgps(xml.ler_texto()),
            "longGPS" => det.set_longgps(xml.ler_texto()),
            "hashComprovante" => det.set_hashcomprovante(xml.ler_texto()),
            "dhHashComprovante" => det.set_dhhashcomprovante(ler_data(&xml.ler_texto())),
            "nProtEvento" => det.set_nprotevento(xml.ler_texto()),
            "dhTentativaEntrega" => det.set_dhtentativaentrega(ler_data(&xml.ler_texto())),
            "nTentativa" => det.set_ntentativa(para_int(&xml.ler_texto())),
            "tpMotivo" => det.set_tpmotivo(str_to_tp_motivo(&xml.ler_texto())),
            "xJustMotivo" => det.set_xjustmotivo(xml.ler_texto()),
            "hashTentativaEntrega" => det.set_hashtentativaentrega(xml.ler_texto()),
            "dhHashTentativaEntrega" => det.set_dhhashtentativaentrega(ler_data(&xml.ler_texto())),
            "tpEventoAut" => det.rtc.set_tpeventoaut(str_to_tp_evento(&xml.ler_texto())),
            "gPgto" => {
                let pagamento = &mut det.rtc.gpgto;
                pagamento.set_idtransacao(xml.atributo("idTransacao"));
                ler_campos(xml, |nome, valor| match nome {
                    "tpMeioPgto" => pagamento.set_tpmeiopgto(valor),
                    "CNPJReceb" => pagamento.set_cnpjreceb(valor),
                    "CNPJBasePSP" => pagamento.set_cnpjbasepsp(valor),
                    _ => {}
                });
            }
            "detPag" => {
                det.detpag.add_item(ler_pagamento(xml));
            }
            "dPrevEntrega" => det.rtc.set_dpreventrega(ler_data(&xml.ler_texto())),
            "indAceitacao" => det.rtc.set_indaceitacao(para_int(&xml.ler_texto())),
            "idEvento" => det.rtc.set_idevento(xml.ler_texto()),
            "dPerda" => det.rtc.set_dperda(ler_data(&xml.ler_texto())),
            "xDecPag" => det.rtc.set_xdecpag(xml.ler_texto()),
            "dest" => ler_dest(xml, det),
            "autXML" => ler_campos(xml, |nome, valor| match nome {
                "CNPJ" => det.autxml.set_cnpj(valor),
                "CPF" => det.autxml.set_cpf(valor),
                _ => {}
            }),
            _ => xml.pular(),
        }
    }
}

fn ler_pagamento(xml: &mut XmlLeitor) -> DetPag {
    let mut pagamento = DetPag::default();
    ler_campos(xml, |nome, valor| match nome {
        "indPag" => pagamento.set_indpag(str_to_ind_pag(&valor)),
        "tPag" => pagamento.set_tpag(str_to_t_pag(&valor)),
        "xPag" => pagamento.set_xpag(valor),
        "vPag" => pagamento.set_vpag(para_f64(&valor)),
        "dPag" => pagamento.set_dpag(ler_data(&valor)),
        "CNPJPag" => pagamento.set_cnpjpag(valor),
        "UFPag" => pagamento.set_ufpag(str_to_uf(&valor)),
        "CNPJIF" => pagamento.card.set_cnpj(valor),
        "tBand" => pagamento.card.set_tband(str_to_t_band(&valor)),
        "cAut" => pagamento.card.set_caut(valor),
        "CNPJReceb" => pagamento.set_cnpjreceb(valor),
        "UFReceb" => pagamento.set_ufreceb(str_to_uf(&valor)),
        _ => {}
    });
    pagamento
}

/// No EPEC, os totais da nota ficam dentro de `dest`.
fn ler_dest(xml: &mut XmlLeitor, det: &mut DetEvento) {
    ler_campos(xml, |nome, valor| match nome {
        "UF" if valor == "EX" => det.dest.set_uf(99),
        "UF" => det.dest.set_uf(uf_to_int(str_to_uf(&valor))),
        "CNPJ" => det.dest.set_cnpj(valor),
        "CPF" => det.dest.set_cpf(valor),
        "idEstrangeiro" => det.dest.set_idestrangeiro(valor),
        "IE" => det.dest.set_ie(valor),
        "vNF" => det.set_vnf(para_f64(&valor)),
        "vICMS" => det.set_vicms(para_f64(&valor)),
        "vST" => det.set_vst(para_f64(&valor)),
        _ => {}
    });
}
