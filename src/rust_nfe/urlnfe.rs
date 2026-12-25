// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use std::sync::LazyLock;

use serde_json::Value;

use crate::base::convdf::{ModeloDF, TpAmb, UF, uf_to_str};
use crate::convnf::{
    TpEmis, VersaoNF, VersaoQrCodeNF, WebServicesNF, versao_nf_to_str, versao_qr_code_nf_to_str,
    web_services_nf_to_metodo,
};

/// Endereços dos serviços, na mesma tabela usada pela CppNFe.
static TABELA: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("urlnfe.json")).expect("urlnfe.json incorporado é válido")
});

fn texto(valor: &Value) -> String {
    valor.as_str().unwrap_or_default().to_string()
}

/// Endereços dos serviços da NF-e e da consulta da NFC-e.
#[derive(Debug, Clone, Copy, Default)]
pub struct UrlNFe;

impl UrlNFe {
    pub fn qr_code(uf: UF, tpamb: TpAmb, versao: VersaoQrCodeNF) -> String {
        Self::inf_nfe_supl("qrcode", uf, tpamb, versao)
    }

    pub fn url_chave(uf: UF, tpamb: TpAmb, versao: VersaoQrCodeNF) -> String {
        Self::inf_nfe_supl("urlchave", uf, tpamb, versao)
    }

    /// Endereço do serviço. O `servidor`, quando informado, vale no lugar do autorizador da UF.
    /// É o caso dos eventos com ambiente autorizador único, como `SVRS` e `AN`.
    /// Devolve um texto vazio quando o serviço não existe para a combinação informada.
    pub fn url_servidor(
        uf: UF,
        tpamb: TpAmb,
        tipo_emissao: TpEmis,
        modelo: ModeloDF,
        versao: VersaoNF,
        servico: WebServicesNF,
        servidor: &str,
    ) -> String {
        let distribuicao = servico == WebServicesNF::NFeDistribuicaoDFe;
        let nfe = distribuicao || modelo == ModeloDF::NFe;
        let documento = &TABELA[if nfe { "nfe" } else { "nfce" }];
        let versao = if distribuicao {
            "1.00"
        } else {
            versao_nf_to_str(versao)
        };
        let prefixo = if tpamb == TpAmb::Homologacao {
            "WH_"
        } else {
            "WP_"
        };

        let servidor = if distribuicao {
            if tpamb == TpAmb::Producao {
                "WP_AN".to_string()
            } else {
                "WH_AN".to_string()
            }
        } else if !servidor.is_empty() {
            format!("{prefixo}{servidor}")
        } else if nfe && tipo_emissao == TpEmis::ContingenciaSvcan {
            format!("{prefixo}SVC-AN")
        } else if nfe && tipo_emissao == TpEmis::ContingenciaSvcrs {
            format!("{prefixo}SVC-RS")
        } else {
            let ambiente = if tpamb == TpAmb::Producao {
                "producao"
            } else {
                "homologacao"
            };
            texto(&documento["uf"][uf_to_str(uf)][ambiente])
        };

        texto(&documento["server"][servidor][versao][web_services_nf_to_metodo(servico)])
    }

    fn inf_nfe_supl(tipo: &str, uf: UF, tpamb: TpAmb, versao: VersaoQrCodeNF) -> String {
        let ambiente = if tpamb == TpAmb::Producao { "p" } else { "h" };
        let uf = &TABELA["nfce"]["qrcode"][uf_to_str(uf)];
        let mut enderecos = &uf[format!("qr_{}", versao_qr_code_nf_to_str(versao))];
        // A versão 3 usa a mesma URL de consulta quando a UF não tem uma entrada própria.
        if enderecos.is_null() && versao == VersaoQrCodeNF::V300 {
            enderecos = &uf["qr_2.00"];
        }
        texto(&enderecos[format!("{tipo}_{ambiente}")])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(uf: UF, emissao: TpEmis, modelo: ModeloDF, servico: WebServicesNF, s: &str) -> String {
        let amb = TpAmb::Homologacao;
        UrlNFe::url_servidor(uf, amb, emissao, modelo, VersaoNF::V400, servico, s)
    }

    #[test]
    fn autorizador_por_uf_contingencia_e_servidor() {
        let servico = WebServicesNF::NFeAutorizacao;
        let normal = url(UF::AM, TpEmis::Normal, ModeloDF::NFe, servico, "");
        let svc = url(
            UF::AM,
            TpEmis::ContingenciaSvcrs,
            ModeloDF::NFe,
            servico,
            "",
        );
        let nfce = url(UF::AM, TpEmis::Normal, ModeloDF::NFCe, servico, "");
        assert!(normal.starts_with("https://") && svc.starts_with("https://"));
        assert_ne!(normal, svc);
        assert_ne!(normal, nfce);
        let evento = WebServicesNF::NFeRecepcaoEvento;
        assert_ne!(
            url(UF::AM, TpEmis::Normal, ModeloDF::NFe, evento, "AN"),
            url(UF::AM, TpEmis::Normal, ModeloDF::NFe, evento, "")
        );
        assert_eq!(
            url(UF::None, TpEmis::Normal, ModeloDF::NFe, servico, ""),
            ""
        );
    }

    #[test]
    fn distribuicao_usa_o_ambiente_nacional() {
        let servico = WebServicesNF::NFeDistribuicaoDFe;
        let am = url(UF::AM, TpEmis::Normal, ModeloDF::NFCe, servico, "");
        assert!(am.starts_with("https://"));
        assert_eq!(am, url(UF::SP, TpEmis::Normal, ModeloDF::NFe, servico, ""));
    }

    #[test]
    fn qr_code_versao_3_usa_a_url_da_versao_2_quando_nao_ha_propria() {
        for uf in [UF::AM, UF::PR, UF::SP, UF::SC, UF::MG] {
            for amb in [TpAmb::Producao, TpAmb::Homologacao] {
                assert!(UrlNFe::qr_code(uf, amb, VersaoQrCodeNF::V300).starts_with("http"));
                assert!(!UrlNFe::url_chave(uf, amb, VersaoQrCodeNF::V200).is_empty());
            }
        }
    }
}
