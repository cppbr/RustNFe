// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

//! Acesso aos serviços web da SEFAZ.

use std::{io::Write, path::Path, thread, time::Duration};

use base64::{Engine, prelude::BASE64_STANDARD};
use chrono::Local;
use flate2::{Compression, write::GzEncoder};
use roxmltree::{Document, Node};

use super::xmlwrite::NAMESPACE_NFE;
use super::{ConfigNFe, RetConsReciNFe, UrlNFe};
use crate::base::convdf::{ModeloDF, TpAmb, UF, str_to_tp_amb, tp_amb_to_str, uf_to_int};
use crate::base::utilitario::{ler_data, para_int, salvar_arquivo};
use crate::base::xml::{XmlEscritor, XmlLeitor, escapar};
use crate::base::{http, schema};
use crate::convnf::{
    IndSinc, TpEmis, VersaoNF, WebServicesNF, ind_sinc_to_str, versao_nf_to_str,
    web_services_nf_to_metodo,
};

const SOAP: &str = "http://www.w3.org/2003/05/soap-envelope";

/// Cada serviço troca uma mensagem por vez. A mensagem retornada só é usada depois de validada.
pub(crate) struct Servico<'a> {
    config: &'a ConfigNFe,
    servico: WebServicesNF,
    /// Autorizador usado no lugar do autorizador da UF, como `SVRS` e `AN`.
    servidor: &'a str,
}

impl<'a> Servico<'a> {
    pub fn new(config: &'a ConfigNFe, servico: WebServicesNF) -> Self {
        Self::no_servidor(config, servico, "")
    }

    pub fn no_servidor(config: &'a ConfigNFe, servico: WebServicesNF, servidor: &'a str) -> Self {
        Self {
            config,
            servico,
            servidor,
        }
    }

    fn operacao(&self) -> &'static str {
        match self.servico {
            WebServicesNF::NFeAutorizacao => "nfeAutorizacaoLote",
            WebServicesNF::NFeRetAutorizacao => "nfeRetAutorizacaoLote",
            WebServicesNF::NFeStatusServico => "nfeStatusServicoNF",
            WebServicesNF::NFeConsultaProtocolo => "nfeConsultaNF",
            WebServicesNF::NFeRecepcaoEvento => "nfeRecepcaoEvento",
            WebServicesNF::NFeInutilizacao => "nfeInutilizacaoNF",
            WebServicesNF::NFeDistribuicaoDFe => "nfeDistDFeInteresse",
            _ => "",
        }
    }

    /// Namespace do WSDL. Termina com o primeiro número da versão, exceto na distribuição.
    fn namespace(&self) -> String {
        let metodo = web_services_nf_to_metodo(self.servico);
        if self.servico == WebServicesNF::NFeDistribuicaoDFe {
            return format!("{NAMESPACE_NFE}/wsdl/{metodo}");
        }
        let versao = versao_nf_to_str(self.config.versao());
        let versao = versao.chars().next().unwrap_or('4');
        format!("{NAMESPACE_NFE}/wsdl/{metodo}{versao}")
    }

    fn url(&self, ambiente: TpAmb) -> Result<String, String> {
        let config = self.config;
        // A inutilização não tem contingência.
        let tipo_emissao = if self.servico == WebServicesNF::NFeInutilizacao {
            TpEmis::Normal
        } else {
            config.tipo_emissao()
        };
        let url = UrlNFe::url_servidor(
            config.webservices.uf(),
            ambiente,
            tipo_emissao,
            config.modelo(),
            VersaoNF::V400,
            self.servico,
            self.servidor,
        );
        if url.is_empty() {
            return Err(format!(
                "Não há endereço do serviço {} para a UF, o ambiente e o modelo configurados.",
                web_services_nf_to_metodo(self.servico)
            ));
        }
        Ok(url)
    }

    /// Envelope SOAP 1.2 e o `Content-Type` com a operação. Alguns autorizadores recusam a
    /// mensagem sem a operação.
    fn envelope(&self, mensagem: &str, compactada: bool) -> (String, String) {
        let namespace = self.namespace();
        let operacao = self.operacao();
        let corpo = if self.servico == WebServicesNF::NFeDistribuicaoDFe {
            format!(
                "<{operacao} xmlns=\"{namespace}\"><nfeDadosMsg>{mensagem}</nfeDadosMsg></{operacao}>"
            )
        } else {
            let zip = if compactada { "Zip" } else { "" };
            format!("<nfeDadosMsg{zip} xmlns=\"{namespace}\">{mensagem}</nfeDadosMsg{zip}>")
        };
        let zip = if compactada { "Zip" } else { "" };
        (
            format!(
                "<?xml version=\"1.0\" encoding=\"utf-8\"?>\
                 <soap12:Envelope xmlns:soap12=\"{SOAP}\">\
                 <soap12:Body>{corpo}</soap12:Body></soap12:Envelope>"
            ),
            format!("application/soap+xml; charset=utf-8; action=\"{namespace}/{operacao}{zip}\""),
        )
    }

    /// Envia a mensagem, já validada, e devolve o elemento `retorno` da resposta.
    pub fn enviar(&self, mensagem: &str, retorno: &str) -> Result<String, String> {
        self.enviar_no_ambiente(mensagem, retorno, self.config.webservices.tpamb())
    }

    pub fn enviar_no_ambiente(
        &self,
        mensagem: &str,
        retorno: &str,
        ambiente: TpAmb,
    ) -> Result<String, String> {
        if !self.config.certificado.carregado() {
            return Err("Carregue o certificado digital antes de acessar o webservice.".into());
        }
        if !matches!(ambiente, TpAmb::Producao | TpAmb::Homologacao) {
            return Err("Informe o ambiente, produção ou homologação, na configuração.".into());
        }
        let url = self.url(ambiente)?;
        self.log("env_", mensagem, ".xml");

        let compactada = self.compactar(mensagem)?;
        let (envelope, content_type) = match &compactada {
            Some(base64) => self.envelope(base64, true),
            None => self.envelope(mensagem, false),
        };
        let resposta = http::postar(
            &url,
            &envelope,
            &content_type,
            &self.config.webservices,
            &self.config.certificado,
        )?;
        match extrair_elemento(&resposta, retorno) {
            Ok(elemento) => {
                self.log("ret_", &elemento, ".xml");
                Ok(elemento)
            }
            Err(erro) => {
                // O servidor pode responder com uma página de erro.
                self.log("err_", &resposta, ".html");
                Err(erro)
            }
        }
    }

    /// Lote de notas em GZip e Base64, quando configurado e acima do tamanho mínimo.
    fn compactar(&self, mensagem: &str) -> Result<Option<String>, String> {
        let config = &self.config.webservices;
        let minimo = config.compactar_acima_de().max(1).saturating_mul(1024);
        if self.servico != WebServicesNF::NFeAutorizacao
            || !config.compactar()
            || mensagem.len() <= minimo
        {
            return Ok(None);
        }
        let mut gzip = GzEncoder::new(Vec::new(), Compression::default());
        gzip.write_all(mensagem.as_bytes())
            .and_then(|()| gzip.finish())
            .map(|bytes| Some(BASE64_STANDARD.encode(bytes)))
            .map_err(|erro| format!("Erro ao compactar o lote: {erro}"))
    }

    /// Grava a mensagem na pasta de logs, quando configurado. Uma falha aqui não impede o envio.
    fn log(&self, prefixo: &str, conteudo: &str, extensao: &str) {
        if !self.config.arquivos.salvar_logs() {
            return;
        }
        let nome = format!(
            "{prefixo}{}_{}",
            web_services_nf_to_metodo(self.servico),
            Local::now().format("%Y%m%d%H%M%S%3f")
        );
        let conteudo = if extensao == ".xml" && !conteudo.starts_with("<?xml") {
            format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>{conteudo}")
        } else {
            conteudo.to_string()
        };
        let _ = salvar_arquivo(
            self.config.caminho_logs(),
            &nome,
            extensao,
            conteudo.as_bytes(),
        );
    }
}

/// Valida o XML com o schema da pasta configurada.
pub(crate) fn validar(config: &ConfigNFe, xml: &str, schema: &str) -> Result<(), String> {
    let pasta = config.arquivos.caminho_schema();
    if pasta.is_empty() {
        return Err("Informe a pasta dos schemas XSD na configuração.".into());
    }
    schema::validar_xml(xml, Path::new(pasta), schema)
}

/// Retira da resposta o único elemento da NF-e com o nome informado.
///
/// O texto é preservado, porque pode estar assinado. Os namespaces declarados acima do elemento
/// são repetidos nele.
pub(crate) fn extrair_elemento(resposta: &str, nome: &str) -> Result<String, String> {
    let documento = Document::parse(resposta)
        .map_err(|_| "O retorno do webservice não é um XML válido.".to_string())?;
    let mut elementos = documento
        .descendants()
        .filter(|no| no.has_tag_name((NAMESPACE_NFE, nome)));
    let (Some(elemento), None) = (elementos.next(), elementos.next()) else {
        let motivo = documento
            .descendants()
            .find(|no| no.is_element() && matches!(no.tag_name().name(), "Text" | "faultstring"))
            .and_then(|no| no.text());
        return Err(match motivo {
            Some(motivo) => format!("O webservice recusou a mensagem: {}", motivo.trim()),
            None => format!("O retorno do webservice deve conter um único {nome}."),
        });
    };
    Ok(isolar(elemento, resposta))
}

/// Texto do elemento, com as declarações de namespace que ele herda.
pub(crate) fn isolar(elemento: Node, xml: &str) -> String {
    let texto = &xml[elemento.range()];
    let abertura = &texto[..texto.find('>').unwrap_or(texto.len())];
    let mut declaracoes = String::new();
    for ns in elemento.namespaces() {
        let atributo = match ns.name() {
            Some("xml") => continue,
            Some(prefixo) => format!("xmlns:{prefixo}"),
            None => "xmlns".to_string(),
        };
        let declarado = abertura
            .split_ascii_whitespace()
            .any(|parte| parte.split('=').next() == Some(atributo.as_str()));
        if !declarado {
            declaracoes.push_str(&format!(" {atributo}=\"{}\"", escapar(ns.uri())));
        }
    }
    let nome = abertura
        .find(|c: char| c.is_ascii_whitespace() || c == '/')
        .unwrap_or(abertura.len());
    format!("{}{declaracoes}{}", &texto[..nome], &texto[nome..])
}

/// Mensagem com a raiz e os campos simples informados.
pub(crate) fn mensagem(raiz: &str, versao: &str, campos: &[(&str, &str)]) -> String {
    let mut xml = XmlEscritor::new();
    xml.abrir(raiz);
    xml.atributo("xmlns", NAMESPACE_NFE);
    xml.atributo("versao", versao);
    for (nome, valor) in campos {
        xml.texto(nome, valor);
    }
    xml.concluir()
}

/// O que o lote contém e define o servidor e a forma de envio.
#[derive(Debug, Default, PartialEq)]
struct Lote {
    quantidade: usize,
    com_nfce: bool,
    com_ie: bool,
    sem_ie: bool,
}

impl Lote {
    fn ler(notas: &str, modelo: ModeloDF) -> Result<Self, String> {
        let xml = format!("<lote>{notas}</lote>");
        let documento = Document::parse(&xml).map_err(|erro| format!("Lote inválido: {erro}"))?;
        let mut lote = Self {
            com_nfce: modelo == ModeloDF::NFCe,
            ..Self::default()
        };
        for nota in documento.root_element().children() {
            if nota.tag_name().name() != "NFe" {
                continue;
            }
            lote.quantidade += 1;
            let campo = |grupo: &str, nome: &str| {
                nota.descendants()
                    .find(|no| {
                        no.tag_name().name() == nome
                            && no
                                .parent_element()
                                .is_some_and(|pai| pai.tag_name().name() == grupo)
                    })
                    .and_then(|no| no.text())
                    .unwrap_or_default()
                    .trim()
                    .to_string()
            };
            // O modelo do XML também identifica a NFC-e quando a configuração diverge.
            let nfce = match campo("ide", "mod").as_str() {
                "65" => true,
                "55" => false,
                _ => modelo == ModeloDF::NFCe,
            };
            lote.com_nfce |= nfce;
            // NT 2026.007: só a NF-e sem emit/IE vai para a SVRS. A NFC-e sem IE segue para a UF,
            // e quem decide a rejeição é a SEFAZ.
            if !nfce {
                let com_ie = !campo("emit", "IE").is_empty();
                lote.com_ie |= com_ie;
                lote.sem_ie |= !com_ie;
            }
        }
        Ok(lote)
    }

    fn conferir(&self, tipo_emissao: TpEmis) -> Result<(), String> {
        if self.quantidade == 0 {
            return Err("Não há nota assinada para enviar.".into());
        }
        if self.com_nfce && self.quantidade > 1 {
            return Err("Envie uma única NFC-e por lote de autorização.".into());
        }
        if self.sem_ie && self.com_ie {
            return Err(
                "Envie NF-e de contribuinte exclusivo do IBS/CBS (sem IE) em lote separado das \
                 demais notas."
                    .into(),
            );
        }
        let svc = matches!(
            tipo_emissao,
            TpEmis::ContingenciaSvcan | TpEmis::ContingenciaSvcrs
        );
        if self.sem_ie && svc {
            return Err(
                "NF-e de contribuinte exclusivo do IBS/CBS (sem IE) não admite contingência SVC: \
                 a autorização é somente na SVRS (NT 2026.007, C17-11)."
                    .into(),
            );
        }
        Ok(())
    }
}

/// Envia o lote e, no processamento assíncrono, consulta o recibo.
///
/// `Ok` indica que houve resposta válida. A autorização está no `cStat` do retorno e de cada
/// protocolo.
pub(crate) fn autorizar(
    config: &ConfigNFe,
    num_lote: i32,
    notas: &str,
    retorno: &mut RetConsReciNFe,
) -> Result<(), String> {
    retorno.clear();
    let lote = Lote::ler(notas, config.modelo())?;
    lote.conferir(config.tipo_emissao())?;
    let ind_sinc = if lote.quantidade == 1 {
        IndSinc::Sim
    } else {
        config.indicador_sincrono()
    };
    let servidor = if lote.sem_ie { "SVRS" } else { "" };
    let versao = versao_nf_to_str(config.versao());

    let mut xml = XmlEscritor::new();
    xml.abrir("enviNFe");
    xml.atributo("xmlns", NAMESPACE_NFE);
    xml.atributo("versao", versao);
    xml.texto("idLote", &num_lote.to_string());
    xml.texto("indSinc", ind_sinc_to_str(ind_sinc));
    xml.trecho(notas);
    let xml = xml.concluir();
    validar(config, &xml, &format!("enviNFe_v{versao}.xsd"))?;
    let resposta = Servico::no_servidor(config, WebServicesNF::NFeAutorizacao, servidor)
        .enviar(&xml, "retEnviNFe")?;
    ler_retorno(config, &resposta, "retEnviNFe", retorno)?;

    // Sem recibo, o lote foi recusado ou já veio processado.
    if ind_sinc == IndSinc::Sim || retorno.nrec().is_empty() {
        return Ok(());
    }
    consultar_recibo(config, servidor, versao, retorno)
}

fn consultar_recibo(
    config: &ConfigNFe,
    servidor: &str,
    versao: &str,
    retorno: &mut RetConsReciNFe,
) -> Result<(), String> {
    let tentativas = match config.webservices.tentativas() {
        0 => 2,
        tentativas => tentativas,
    };
    let espera = match config.webservices.timeout_assincrono() {
        0 => 8000,
        espera => espera,
    };
    let xml = mensagem(
        "consReciNFe",
        versao,
        &[
            ("tpAmb", tp_amb_to_str(config.webservices.tpamb())),
            ("nRec", retorno.nrec()),
        ],
    );
    validar(config, &xml, &format!("consReciNFe_v{versao}.xsd"))?;
    let servico = Servico::no_servidor(config, WebServicesNF::NFeRetAutorizacao, servidor);
    for _ in 0..tentativas {
        thread::sleep(Duration::from_millis(espera.into()));
        let resposta = servico.enviar(&xml, "retConsReciNFe")?;
        ler_retorno(config, &resposta, "retConsReciNFe", retorno)?;
        // 105: lote em processamento.
        if retorno.cstat() != 105 {
            break;
        }
    }
    Ok(())
}

pub(crate) fn ler_retorno(
    config: &ConfigNFe,
    resposta: &str,
    raiz: &str,
    retorno: &mut RetConsReciNFe,
) -> Result<(), String> {
    let versao = versao_nf_to_str(config.versao());
    validar(config, resposta, &format!("{raiz}_v{versao}.xsd"))
        .map_err(|erro| format!("O retorno do webservice não é válido. {erro}"))?;
    let xml = &mut XmlLeitor::new(resposta)?;
    retorno.set_versao(xml.atributo("versao"));
    while xml.proximo_inicio() {
        match xml.nome() {
            "tpAmb" => retorno.set_tpamb(str_to_tp_amb(&xml.ler_texto())),
            "verAplic" => retorno.set_veraplic(xml.ler_texto()),
            "nRec" => retorno.set_nrec(xml.ler_texto()),
            "cStat" => retorno.set_cstat(para_int(&xml.ler_texto())),
            "xMotivo" => retorno.set_xmotivo(xml.ler_texto()),
            "cUF" => retorno.set_cuf(para_int(&xml.ler_texto())),
            "dhRecbto" => retorno.set_dhrecbto(ler_data(&xml.ler_texto())),
            "cMsg" => retorno.set_cmsg(para_int(&xml.ler_texto())),
            "xMsg" => retorno.set_xmsg(xml.ler_texto()),
            "infRec" => {
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "nRec" => retorno.set_nrec(xml.ler_texto()),
                        _ => xml.pular(),
                    }
                }
            }
            "protNFe" => {
                retorno.protnfe.obj.ler_xml(xml);
                retorno.protnfe.add();
            }
            _ => xml.pular(),
        }
    }
    Ok(())
}

/// Código da UF configurada.
pub(crate) fn codigo_uf(config: &ConfigNFe) -> Result<i32, String> {
    match config.webservices.uf() {
        UF::None => Err("Informe a UF na configuração.".into()),
        uf => Ok(uf_to_int(uf)),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn retira_o_elemento_da_resposta() {
        let resposta = format!(
            "<?xml version=\"1.0\"?><s:Envelope xmlns:s=\"{SOAP}\" xmlns:x=\"urn:x\"><s:Body>\
             <r xmlns=\"urn:ws\"><retEnviNFe versao=\"4.00\" xmlns=\"{NAMESPACE_NFE}\">\
             <cStat>1 </cStat></retEnviNFe></r></s:Body></s:Envelope>"
        );
        let elemento = extrair_elemento(&resposta, "retEnviNFe").unwrap();
        assert!(elemento.starts_with("<retEnviNFe xmlns:"), "{elemento}");
        assert!(elemento.contains(" xmlns:x=\"urn:x\""));
        assert!(elemento.ends_with("<cStat>1 </cStat></retEnviNFe>"));
        assert_eq!(elemento.matches("xmlns=").count(), 1);
        assert!(Document::parse(&elemento).is_ok());
        assert!(extrair_elemento(&resposta, "retConsReciNFe").is_err());
        assert!(extrair_elemento("<html>", "retEnviNFe").is_err());
    }

    #[test]
    fn informa_a_falha_soap() {
        let resposta = format!(
            "<s:Envelope xmlns:s=\"{SOAP}\"><s:Body><s:Fault><s:Reason>\
             <s:Text>Action inválida</s:Text></s:Reason></s:Fault></s:Body></s:Envelope>"
        );
        let erro = extrair_elemento(&resposta, "retEnviNFe").unwrap_err();
        assert!(erro.ends_with("Action inválida"));
    }

    fn nota(modelo: &str, ie: &str) -> String {
        format!(
            "<NFe xmlns=\"{NAMESPACE_NFE}\"><infNFe><ide><mod>{modelo}</mod></ide>\
             <emit><IE>{ie}</IE></emit></infNFe></NFe>"
        )
    }

    #[test]
    fn lote_separa_nfce_e_emitente_sem_ie() {
        let ler = |notas: &str| Lote::ler(notas, ModeloDF::NFe).unwrap();
        let normal = TpEmis::Normal;
        assert!(ler("").conferir(normal).is_err());
        assert!(ler(&nota("55", "1").repeat(2)).conferir(normal).is_ok());
        assert!(ler(&nota("65", "1").repeat(2)).conferir(normal).is_err());

        let sem_ie = ler(&nota("55", " "));
        assert!(sem_ie.sem_ie && !sem_ie.com_ie);
        assert!(sem_ie.conferir(normal).is_ok());
        assert!(sem_ie.conferir(TpEmis::ContingenciaSvcan).is_err());
        let misto = format!("{}{}", nota("55", ""), nota("55", "1"));
        assert!(ler(&misto).conferir(normal).is_err());
        // A NFC-e sem IE segue para a UF.
        assert!(!ler(&nota("65", "")).sem_ie);
    }

    #[test]
    fn envelope_informa_a_operacao() {
        let config = ConfigNFe::default();
        let servico = Servico::new(&config, WebServicesNF::NFeAutorizacao);
        let (envelope, tipo) = servico.envelope("QUJD", true);
        assert!(tipo.ends_with("/wsdl/NFeAutorizacao4/nfeAutorizacaoLoteZip\""));
        assert!(envelope.contains("<nfeDadosMsgZip xmlns="));
        let servico = Servico::new(&config, WebServicesNF::NFeDistribuicaoDFe);
        let (envelope, tipo) = servico.envelope("<a/>", false);
        assert!(tipo.ends_with("/wsdl/NFeDistribuicaoDFe/nfeDistDFeInteresse\""));
        assert!(envelope.contains("<nfeDadosMsg><a/></nfeDadosMsg></nfeDistDFeInteresse>"));
    }

    #[test]
    fn sem_certificado_nao_envia() {
        let config = ConfigNFe::default();
        let servico = Servico::new(&config, WebServicesNF::NFeStatusServico);
        assert!(servico.enviar("<a/>", "a").is_err());
    }
}
