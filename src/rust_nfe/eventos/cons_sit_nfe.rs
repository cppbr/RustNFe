// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::leitura::{ler_inf_evento_ret, ler_proc_evento};
use crate::base::convdf::{str_to_tp_amb, tp_amb_to_str};
use crate::base::utilitario::{extrair, ler_data, para_int};
use crate::base::xml::XmlLeitor;
use crate::convnf::{WebServicesNF, chave_admite_contrib_exclusivo_ibscbs};
use crate::rust_nfe::wsnfe::{Servico, mensagem, validar};
use crate::rust_nfe::xmlwrite::nfe_proc;
use crate::rust_nfe::{ConfigNFe, NotaFiscal, RetConsSitNFe};

/// Consulta a situação de uma nota pela chave de acesso.
#[derive(Debug, Clone, Default)]
pub struct ConsSitNFe {
    pub retorno: RetConsSitNFe,
    versao: String,
    contribuinte_exclusivo_ibscbs: bool,
    erro: String,
}

impl ConsSitNFe {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Versão do leiaute. Sem informar, é a 4.00.
    pub fn versao(&self) -> &str {
        &self.versao
    }

    pub fn set_versao(&mut self, versao: impl Into<String>) {
        self.versao = versao.into();
    }

    /// Informa que a nota é de contribuinte exclusivo do IBS/CBS, emitida sem IE, e só é
    /// encontrada na SVRS (NT 2026.007). Com a nota carregada em `NotaFiscal`, a biblioteca
    /// identifica isso sozinha. Vale até `clear()`.
    pub fn contribuinte_exclusivo_ibscbs(&self) -> bool {
        self.contribuinte_exclusivo_ibscbs
    }

    pub fn set_contribuinte_exclusivo_ibscbs(&mut self, valor: bool) {
        self.contribuinte_exclusivo_ibscbs = valor;
    }

    pub fn erro(&self) -> &str {
        &self.erro
    }

    /// Consulta a chave e atualiza o protocolo da nota correspondente, se estiver carregada.
    ///
    /// `salvar_xml_nota` grava o XML da nota com o protocolo. `vincular_evento` reúne a nota e o
    /// retorno da consulta, com os eventos, em um único XML.
    pub fn consultar(
        &mut self,
        config: &ConfigNFe,
        nota_fiscal: &mut NotaFiscal,
        chnfe: &str,
        salvar_xml_nota: bool,
        vincular_evento: bool,
    ) -> bool {
        let resultado = self
            .enviar(config, nota_fiscal, chnfe.trim())
            .and_then(|()| {
                self.tratar_retorno(config, nota_fiscal, salvar_xml_nota, vincular_evento)
            });
        self.erro = resultado.err().unwrap_or_default();
        self.erro.is_empty()
    }

    fn enviar(
        &mut self,
        config: &ConfigNFe,
        nota_fiscal: &NotaFiscal,
        chnfe: &str,
    ) -> Result<(), String> {
        self.retorno.clear();
        if self.versao.is_empty() {
            self.versao = "4.00".into();
        }
        let xml = mensagem(
            "consSitNFe",
            &self.versao,
            &[
                ("tpAmb", tp_amb_to_str(config.webservices.tpamb())),
                ("xServ", "CONSULTAR"),
                ("chNFe", chnfe),
            ],
        );
        validar(config, &xml, &format!("consSitNFe_v{}.xsd", self.versao))?;
        let sem_ie = chave_admite_contrib_exclusivo_ibscbs(chnfe)
            && (self.contribuinte_exclusivo_ibscbs || nota_fiscal.emitente_sem_ie(chnfe));
        let servidor = if sem_ie { "SVRS" } else { "" };
        let resposta = Servico::no_servidor(config, WebServicesNF::NFeConsultaProtocolo, servidor)
            .enviar(&xml, "retConsSitNFe")?;
        validar(
            config,
            &resposta,
            &format!("retConsSitNFe_v{}.xsd", self.versao),
        )
        .map_err(|erro| format!("O retorno do webservice não é válido. {erro}"))?;
        self.retorno = ler(&resposta)?;
        Ok(())
    }

    fn tratar_retorno(
        &mut self,
        config: &ConfigNFe,
        nota_fiscal: &mut NotaFiscal,
        salvar_xml_nota: bool,
        vincular_evento: bool,
    ) -> Result<(), String> {
        let retorno = &mut self.retorno;
        let falha = |erro| format!("A consulta foi feita, mas houve erro ao salvar o XML: {erro}");
        if config.arquivos.salvar() {
            retorno
                .salvar_xml(config.caminho_consulta(), "")
                .map_err(falha)?;
        }
        // Uso autorizado (inclusive com alerta ou fora de prazo), cancelado ou denegado.
        if !matches!(retorno.cstat(), 100 | 101 | 110 | 120 | 150)
            || retorno.protnfe.chnfe() != retorno.chnfe()
        {
            return Ok(());
        }
        for nota in &mut nota_fiscal.nfe {
            if nota.chnfe() != retorno.chnfe() {
                continue;
            }
            let xml = if nota.xml_assinado().is_empty() {
                nota.xml_original()
            } else {
                nota.xml_assinado()
            };
            let mut processado = nfe_proc(&extrair(xml, "<NFe xmlns", "</NFe>"), &retorno.protnfe);
            if vincular_evento {
                processado = format!("<DFe>{processado}{}</DFe>", retorno.xml());
            }
            retorno.protnfe.set_xml(processado.as_str());
            nota.set_xml_autorizado(processado);
            nota.protnfe = retorno.protnfe.clone();
            if salvar_xml_nota {
                retorno
                    .protnfe
                    .salvar_xml(config.caminho_nf(), "")
                    .map_err(falha)?;
            }
        }
        Ok(())
    }
}

fn ler(resposta: &str) -> Result<RetConsSitNFe, String> {
    let mut retorno = RetConsSitNFe::default();
    retorno.set_xml(resposta);
    let xml = &mut XmlLeitor::new(resposta)?;
    retorno.set_versao(xml.atributo("versao"));
    while xml.proximo_inicio() {
        match xml.nome() {
            "tpAmb" => retorno.set_tpamb(str_to_tp_amb(&xml.ler_texto())),
            "verAplic" => retorno.set_veraplic(xml.ler_texto()),
            "cStat" => retorno.set_cstat(para_int(&xml.ler_texto())),
            "xMotivo" => retorno.set_xmotivo(xml.ler_texto()),
            "cUF" => retorno.set_cuf(para_int(&xml.ler_texto())),
            "dhRecbto" => retorno.set_dhrecbto(ler_data(&xml.ler_texto())),
            "chNFe" => retorno.set_chnfe(xml.ler_texto()),
            "protNFe" => retorno.protnfe.ler_xml(xml),
            "retCancNFe" => {
                retorno.retcancnfe.set_versao(xml.atributo("versao"));
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "infCanc" => ler_inf_evento_ret(xml, &mut retorno.retcancnfe.infcanc),
                        _ => xml.pular(),
                    }
                }
            }
            "procEventoNFe" => retorno.proceventonfe.add_item(ler_proc_evento(xml)),
            _ => xml.pular(),
        }
    }
    Ok(retorno)
}

#[cfg(test)]
pub(super) mod testes {
    use std::{fs, path::Path};

    use super::*;

    pub fn percorrer(pasta: &Path, fim: &str, ler: &mut dyn FnMut(&str)) {
        for item in fs::read_dir(pasta).into_iter().flatten().flatten() {
            let caminho = item.path();
            if caminho.is_dir() {
                percorrer(&caminho, fim, ler);
            } else if caminho.to_string_lossy().ends_with(fim) {
                ler(&fs::read_to_string(&caminho).unwrap());
            }
        }
    }

    /// Lê consultas reais, quando a pasta delas é informada.
    #[test]
    fn le_retornos_reais() {
        let Ok(pasta) = std::env::var("RUSTNFE_XML_DIR") else {
            return;
        };
        let pasta = Path::new(&pasta);
        let mut consultas = 0;
        percorrer(pasta, "-consSitNFe.xml", &mut |xml| {
            let retorno = ler(&extrair(xml, "<retConsSitNFe", "</retConsSitNFe>")).unwrap();
            assert!(retorno.cstat() > 0 && retorno.chnfe().len() == 44);
            assert_eq!(
                retorno.proceventonfe.count(),
                xml.matches("<procEventoNFe").count()
            );
            assert_eq!(
                retorno.protnfe.chnfe().is_empty(),
                !xml.contains("<protNFe")
            );
            for evento in &retorno.proceventonfe {
                assert_eq!(evento.evento.infevento.chnfe(), retorno.chnfe());
                assert!(!evento.retevento.infevento.nprot().is_empty());
            }
            consultas += 1;
        });
        eprintln!("{consultas} consultas lidas");
    }
}
