// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use std::{collections::HashMap, sync::LazyLock};

use regex::Regex;

use super::leitura::ler_campos;
use crate::base::assinatura::assinar_xml;
use crate::base::convdf::{
    ModeloDF, TpAmb, UF, int_to_uf, modelo_df_to_str, str_to_modelo_df, str_to_tp_amb,
    tp_amb_to_str,
};
use crate::base::utilitario::{agora, ano, ler_data, para_int, salvar_arquivo, zeros_a_esquerda};
use crate::base::xml::{XmlEscritor, XmlLeitor};
use crate::convnf::WebServicesNF;
use crate::rust_nfe::ConfigNFe;
use crate::rust_nfe::wsnfe::{Servico, codigo_uf, extrair_elemento, validar};
use crate::rust_nfe::xmlwrite::NAMESPACE_NFE;

/// Campos comuns ao pedido e ao retorno de inutilização.
#[derive(Debug, Clone, Default)]
pub struct InfInut {
    id: String,
    tpamb: TpAmb,
    xserv: String,
    cuf: i32,
    ano: i32,
    cnpj: String,
    r#mod: Option<ModeloDF>,
    serie: Option<i32>,
    nnfini: i32,
    nnffin: i32,
    xjust: String,
    veraplic: String,
    cstat: i32,
    xmotivo: String,
    dhrecbto: Option<String>,
    nprot: String,
}

impl InfInut {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Calculado automaticamente na geração do pedido.
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn set_id(&mut self, id: impl Into<String>) {
        self.id = id.into();
    }

    /// Ambiente, UF e modelo não informados usam ConfigNFe.
    pub fn tpamb(&self) -> TpAmb {
        self.tpamb
    }

    pub fn set_tpamb(&mut self, tpamb: TpAmb) {
        self.tpamb = tpamb;
    }

    pub fn xserv(&self) -> &str {
        &self.xserv
    }

    pub fn set_xserv(&mut self, xserv: impl Into<String>) {
        self.xserv = xserv.into();
    }

    pub fn cuf(&self) -> i32 {
        self.cuf
    }

    pub fn set_cuf(&mut self, cuf: i32) {
        self.cuf = cuf;
    }

    /// Ano com duas posições (por exemplo, 26 para 2026).
    pub fn ano(&self) -> i32 {
        self.ano
    }

    pub fn set_ano(&mut self, ano: i32) {
        self.ano = ano;
    }

    pub fn cnpj(&self) -> &str {
        &self.cnpj
    }

    pub fn set_cnpj(&mut self, cnpj: impl Into<String>) {
        self.cnpj = cnpj.into();
    }

    pub fn r#mod(&self) -> Option<ModeloDF> {
        self.r#mod
    }

    pub fn set_mod(&mut self, r#mod: ModeloDF) {
        self.r#mod = Some(r#mod);
    }

    pub fn serie(&self) -> Option<i32> {
        self.serie
    }

    pub fn set_serie(&mut self, serie: i32) {
        self.serie = Some(serie);
    }

    pub fn nnfini(&self) -> i32 {
        self.nnfini
    }

    pub fn set_nnfini(&mut self, nnfini: i32) {
        self.nnfini = nnfini;
    }

    pub fn nnffin(&self) -> i32 {
        self.nnffin
    }

    pub fn set_nnffin(&mut self, nnffin: i32) {
        self.nnffin = nnffin;
    }

    pub fn xjust(&self) -> &str {
        &self.xjust
    }

    pub fn set_xjust(&mut self, xjust: impl Into<String>) {
        self.xjust = xjust.into();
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
}

#[derive(Debug, Clone, Default)]
pub struct RetInutNFe {
    pub infinut: InfInut,
    versao: String,
    xml: String,
}

impl RetInutNFe {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn versao(&self) -> &str {
        &self.versao
    }

    pub fn set_versao(&mut self, versao: impl Into<String>) {
        self.versao = versao.into();
    }

    /// `retInutNFe` recebido.
    pub fn xml(&self) -> &str {
        &self.xml
    }
}

/// Inutilização de uma faixa de numeração.
#[derive(Debug, Clone)]
pub struct InutNFe {
    pub infinut: InfInut,
    pub retinutnfe: RetInutNFe,
    versao: String,
    erro: String,
    xml_original: String,
    xml_assinado: String,
    xml: String,
}

impl Default for InutNFe {
    fn default() -> Self {
        Self {
            infinut: InfInut::default(),
            retinutnfe: RetInutNFe::default(),
            versao: "4.00".into(),
            erro: String::new(),
            xml_original: String::new(),
            xml_assinado: String::new(),
            xml: String::new(),
        }
    }
}

impl InutNFe {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn versao(&self) -> &str {
        &self.versao
    }

    pub fn set_versao(&mut self, versao: impl Into<String>) {
        self.versao = versao.into();
    }

    pub fn erro(&self) -> &str {
        &self.erro
    }

    pub fn xml_original(&self) -> &str {
        &self.xml_original
    }

    pub fn xml_assinado(&self) -> &str {
        &self.xml_assinado
    }

    /// XML processado, disponível somente após a confirmação correspondente ao pedido.
    pub fn xml(&self) -> &str {
        &self.xml
    }

    fn concluir(&mut self, resultado: Result<(), String>) -> bool {
        self.erro = resultado.err().unwrap_or_default();
        self.erro.is_empty()
    }

    /// Monta, assina e valida o pedido. Em caso de falha, o motivo fica em [`Self::erro`].
    pub fn gerar_xml(&mut self, config: &ConfigNFe) -> bool {
        let resultado = self.gerar(config);
        self.concluir(resultado)
    }

    /// Envia o pedido. O retorno indica o processamento técnico: a homologação exige
    /// `retinutnfe.infinut.cstat()` igual a 102.
    pub fn inutilizar(&mut self, config: &ConfigNFe) -> bool {
        let resultado = self.gerar(config).and_then(|()| {
            let retorno = Servico::new(config, WebServicesNF::NFeInutilizacao)
                .enviar(&self.xml_assinado, "retInutNFe")?;
            self.ler(config, &retorno)
        });
        self.concluir(resultado)
    }

    /// Lê o `retInutNFe`, isolado ou dentro da resposta SOAP, e o valida pelo schema.
    pub fn ler_retorno(&mut self, config: &ConfigNFe, xml: &str) -> bool {
        let resultado = self.ler(config, xml);
        self.concluir(resultado)
    }

    fn preparar(&mut self, config: &ConfigNFe) -> Result<(), String> {
        static CNPJ: LazyLock<Regex> =
            LazyLock::new(|| Regex::new("^[0-9A-Z]{12}[0-9]{2}$").unwrap());
        if self.versao.is_empty() {
            self.versao = "4.00".into();
        }
        let ambiente = config.webservices.tpamb();
        let uf = codigo_uf(config)?;
        let inf = &mut self.infinut;
        if inf.tpamb == TpAmb::None {
            inf.tpamb = ambiente;
        }
        if inf.cuf == 0 {
            inf.cuf = uf;
        }
        if inf.xserv.is_empty() {
            inf.xserv = "INUTILIZAR".into();
        }
        let modelo = *inf.r#mod.get_or_insert(config.modelo());
        let serie = inf.serie.unwrap_or(-1);
        let justificativa = inf.xjust.chars().count();
        let ano_atual = ano(Some(&agora())).unwrap_or_default() % 100;

        let erro = if self.versao != "4.00" {
            "Inutilização exige a versão 4.00."
        } else if !matches!(inf.tpamb, TpAmb::Producao | TpAmb::Homologacao)
            || inf.tpamb != ambiente
        {
            "O ambiente do pedido diverge do ambiente configurado."
        } else if inf.cuf != uf {
            "A UF do pedido diverge da UF configurada."
        } else if matches!(int_to_uf(inf.cuf), UF::AC | UF::BA | UF::SP) {
            // Regra I01a, rejeição 998: desativado desde 11/11/2026.
            "Serviço de inutilização desativado para AC, BA e SP (NT 2023.002 v1.02)."
        } else if modelo != config.modelo() {
            "Informe o modelo 55 ou 65 correspondente ao modelo configurado."
        } else if inf.xserv != "INUTILIZAR" {
            "O serviço solicitado deve ser INUTILIZAR."
        } else if inf.ano < 6 || inf.ano > ano_atual {
            "Informe o ano com duas posições, de 06 até o ano atual."
        } else if !CNPJ.is_match(&inf.cnpj) {
            "Informe o CNPJ com 14 posições, com letras permitidas nas primeiras 12 posições."
        } else if !(0..=999).contains(&serie) || (910..=969).contains(&serie) {
            "Informe uma série de 0 a 999, exceto a faixa de emitente CPF (910 a 969)."
        } else if inf.nnfini < 1 || inf.nnffin > 999_999_999 || inf.nnffin < inf.nnfini {
            "Informe uma faixa de numeração válida de 1 a 999999999."
        } else if inf.nnffin - inf.nnfini + 1 > 10_000 {
            "A faixa de inutilização não pode exceder 10000 números."
        } else if inf.xjust.trim().chars().count() < 15 || justificativa > 255 {
            "Informe uma justificativa de 15 a 255 caracteres."
        } else {
            inf.id = format!(
                "ID{}{:02}{}{}{serie:03}{:09}{:09}",
                inf.cuf,
                inf.ano,
                inf.cnpj,
                modelo_df_to_str(modelo),
                inf.nnfini,
                inf.nnffin
            );
            return Ok(());
        };
        Err(erro.into())
    }

    fn gerar(&mut self, config: &ConfigNFe) -> Result<(), String> {
        self.infinut.id.clear();
        self.xml_original.clear();
        self.xml_assinado.clear();
        self.xml.clear();
        self.retinutnfe.clear();
        self.preparar(config)?;
        if !config.certificado.carregado() {
            return Err("Carregue o certificado digital antes de inutilizar a numeração.".into());
        }
        let inf = &self.infinut;
        let mut xml = XmlEscritor::new();
        xml.abrir("inutNFe");
        xml.atributo("xmlns", NAMESPACE_NFE);
        xml.atributo("versao", &self.versao);
        xml.abrir("infInut");
        xml.atributo("Id", &inf.id);
        xml.texto("tpAmb", tp_amb_to_str(inf.tpamb));
        xml.texto("xServ", &inf.xserv);
        xml.texto("cUF", &inf.cuf.to_string());
        xml.texto("ano", &zeros_a_esquerda(&inf.ano.to_string(), 2));
        xml.texto("CNPJ", &inf.cnpj);
        xml.texto("mod", modelo_df_to_str(config.modelo()));
        xml.texto("serie", &inf.serie.unwrap_or_default().to_string());
        xml.texto("nNFIni", &inf.nnfini.to_string());
        xml.texto("nNFFin", &inf.nnffin.to_string());
        xml.texto("xJust", &inf.xjust);
        self.xml_original = xml.concluir();
        let assinado = assinar_xml(&self.xml_original, "infInut", &inf.id, &config.certificado)?;
        validar(config, &assinado, "inutNFe_v4.00.xsd")?;
        self.xml_assinado = assinado;
        Ok(())
    }

    fn ler(&mut self, config: &ConfigNFe, resposta: &str) -> Result<(), String> {
        self.xml.clear();
        self.retinutnfe.clear();
        let retorno = extrair_elemento(resposta, "retInutNFe")?;
        validar(config, &retorno, "retInutNFe_v4.00.xsd")?;

        let xml = &mut XmlLeitor::new(&retorno)?;
        self.retinutnfe.set_versao(xml.atributo("versao"));
        let recebidos = campos_de_inf_inut(xml, &mut self.retinutnfe.infinut);
        self.retinutnfe.xml = retorno;

        let mut pedido = InfInut::default();
        let mut enviados = HashMap::new();
        if !self.xml_assinado.is_empty() {
            let xml = &mut XmlLeitor::new(&self.xml_assinado)?;
            enviados = campos_de_inf_inut(xml, &mut pedido);
        }
        let (ambiente, uf) = if enviados.is_empty() {
            (self.infinut.tpamb, self.infinut.cuf)
        } else {
            (pedido.tpamb, pedido.cuf)
        };
        let inf = &self.retinutnfe.infinut;
        if inf.tpamb != ambiente || inf.cuf != uf {
            return Err("O ambiente ou a UF do retorno diverge do pedido enviado.".into());
        }
        // 102: inutilização de número homologada.
        if inf.cstat != 102 {
            return Ok(());
        }
        let corresponde = ["ano", "CNPJ", "mod", "serie", "nNFIni", "nNFFin"]
            .iter()
            .all(|campo| {
                recebidos.contains_key(*campo) && recebidos.get(*campo) == enviados.get(*campo)
            });
        if !corresponde {
            return Err("A confirmação de inutilização não corresponde ao pedido enviado.".into());
        }
        if inf.nprot.is_empty() {
            return Err("A confirmação de inutilização deve informar o protocolo.".into());
        }
        let processado = format!(
            "<ProcInutNFe xmlns=\"{NAMESPACE_NFE}\" versao=\"4.00\">{}{}</ProcInutNFe>",
            self.xml_assinado, self.retinutnfe.xml
        );
        validar(config, &processado, "procInutNFe_v4.00.xsd")?;
        self.xml = processado;
        if config.arquivos.salvar() {
            let nome = format!("{}-procInutNFe", pedido.id.trim_start_matches("ID"));
            salvar_arquivo(config.caminho_evento(), &nome, ".xml", self.xml.as_bytes()).map_err(
                |erro| format!("Não foi possível salvar o XML da inutilização processada: {erro}"),
            )?;
        }
        Ok(())
    }
}

/// Lê `infInut`, do pedido ou do retorno, e devolve também o texto de cada campo.
fn campos_de_inf_inut(xml: &mut XmlLeitor, inf: &mut InfInut) -> HashMap<String, String> {
    let mut campos = HashMap::new();
    while xml.proximo_inicio() {
        if xml.nome() != "infInut" {
            xml.pular();
            continue;
        }
        inf.id = xml.atributo("Id");
        ler_campos(xml, |nome, valor| {
            match nome {
                "tpAmb" => inf.tpamb = str_to_tp_amb(&valor),
                "verAplic" => inf.veraplic.clone_from(&valor),
                "cStat" => inf.cstat = para_int(&valor),
                "xMotivo" => inf.xmotivo.clone_from(&valor),
                "cUF" => inf.cuf = para_int(&valor),
                "ano" => inf.ano = para_int(&valor),
                "CNPJ" => inf.cnpj.clone_from(&valor),
                "mod" => inf.r#mod = str_to_modelo_df(&valor),
                "serie" => inf.serie = Some(para_int(&valor)),
                "nNFIni" => inf.nnfini = para_int(&valor),
                "nNFFin" => inf.nnffin = para_int(&valor),
                "xJust" => inf.xjust.clone_from(&valor),
                "dhRecbto" => inf.dhrecbto = ler_data(&valor),
                "nProt" => inf.nprot.clone_from(&valor),
                _ => {}
            }
            campos.insert(nome.to_string(), valor);
        });
    }
    campos
}

#[cfg(test)]
mod testes {
    use std::path::Path;

    use super::*;
    use crate::base::utilitario::extrair;
    use crate::rust_nfe::eventos::cons_sit_nfe::testes::percorrer;

    /// Confere o retorno de inutilizações reais com o respectivo pedido.
    #[test]
    fn le_inutilizacoes_reais() {
        let (Ok(pasta), Ok(schemas)) = (
            std::env::var("RUSTNFE_XML_DIR"),
            std::env::var("RUSTNFE_SCHEMAS_DIR"),
        ) else {
            return;
        };
        let mut config = ConfigNFe::default();
        config.arquivos.set_caminho_schema(schemas);
        let mut total = 0;
        percorrer(Path::new(&pasta), "-procInutNFe.xml", &mut |xml| {
            let mut inut = InutNFe {
                xml_assinado: extrair(xml, "<inutNFe", "</inutNFe>"),
                ..Default::default()
            };
            let resposta = extrair(xml, "<retInutNFe", "</retInutNFe>");
            assert!(inut.ler_retorno(&config, &resposta), "{}", inut.erro());
            assert_eq!(inut.retinutnfe.infinut.cstat(), 102);

            // O mesmo retorno não serve para outro pedido.
            let serie = extrair(xml, "<serie>", "</serie>");
            inut.xml_assinado = inut.xml_assinado.replace(&serie, "<serie>888</serie>");
            assert!(!inut.ler_retorno(&config, &resposta));
            total += 1;
        });
        eprintln!("{total} inutilizações lidas");
    }
}
