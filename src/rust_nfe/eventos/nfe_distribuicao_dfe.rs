// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use std::io::Read;

use base64::{Engine, prelude::BASE64_STANDARD};
use flate2::read::GzDecoder;

use super::leitura::{ler_campos, ler_proc_evento};
use crate::base::container::Container;
use crate::base::convdf::{TpAmb, str_to_tp_amb, tp_amb_to_str};
use crate::base::utilitario::{ler_data, para_f64, para_int, zeros_a_esquerda};
use crate::base::xml::{XmlEscritor, XmlLeitor};
use crate::convnf::{WebServicesNF, versao_layout};
use crate::rust_nfe::wsnfe::{Servico, extrair_elemento, validar};
use crate::rust_nfe::xmlread::XmlRead;
use crate::rust_nfe::xmlwrite::NAMESPACE_NFE;
use crate::rust_nfe::{ConfigNFe, Nfe, ProcEventoNFe};

/// Limite de cada documento descompactado, para não esgotar a memória.
const DOCUMENTO_MAXIMO: u64 = 32 << 20;

#[derive(Debug, Clone, Default)]
pub struct DistNSU {
    ultnsu: String,
}

impl DistNSU {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn ultnsu(&self) -> &str {
        &self.ultnsu
    }

    pub fn set_ultnsu(&mut self, ultnsu: impl Into<String>) {
        self.ultnsu = ultnsu.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct ConsNSU {
    nsu: String,
}

impl ConsNSU {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nsu(&self) -> &str {
        &self.nsu
    }

    pub fn set_nsu(&mut self, nsu: impl Into<String>) {
        self.nsu = nsu.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct ConsChNFe {
    chnfe: String,
}

impl ConsChNFe {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn chnfe(&self) -> &str {
        &self.chnfe
    }

    pub fn set_chnfe(&mut self, chnfe: impl Into<String>) {
        self.chnfe = chnfe.into();
    }
}

/// Pedido de distribuição. Preencha um documento do interessado e um grupo de consulta.
#[derive(Debug, Clone)]
pub struct DistDFeInt {
    pub distnsu: DistNSU,
    pub consnsu: ConsNSU,
    pub conschnfe: ConsChNFe,
    versao: String,
    tpamb: TpAmb,
    cufautor: String,
    cnpj: String,
    cpf: String,
}

impl Default for DistDFeInt {
    fn default() -> Self {
        Self {
            versao: versao_layout(WebServicesNF::NFeDistribuicaoDFe).to_string(),
            distnsu: Default::default(),
            consnsu: Default::default(),
            conschnfe: Default::default(),
            tpamb: Default::default(),
            cufautor: Default::default(),
            cnpj: Default::default(),
            cpf: Default::default(),
        }
    }
}

impl DistDFeInt {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn versao(&self) -> &str {
        &self.versao
    }

    pub fn set_versao(&mut self, versao: impl Into<String>) {
        self.versao = versao.into();
    }

    /// TpAmb::None usa o ambiente configurado em ConfigNFe.
    pub fn tpamb(&self) -> TpAmb {
        self.tpamb
    }

    pub fn set_tpamb(&mut self, tpamb: TpAmb) {
        self.tpamb = tpamb;
    }

    pub fn cufautor(&self) -> &str {
        &self.cufautor
    }

    pub fn set_cufautor(&mut self, cufautor: impl Into<String>) {
        self.cufautor = cufautor.into();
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

#[derive(Debug, Clone)]
pub struct ResNFe {
    versao: String,
    chnfe: String,
    cnpj: String,
    cpf: String,
    xnome: String,
    ie: String,
    dhemi: Option<String>,
    tpnf: i32,
    vnf: f64,
    digval: String,
    dhrecbto: Option<String>,
    nprot: String,
    csitnfe: i32,
}

impl Default for ResNFe {
    fn default() -> Self {
        Self {
            versao: Default::default(),
            chnfe: Default::default(),
            cnpj: Default::default(),
            cpf: Default::default(),
            xnome: Default::default(),
            ie: Default::default(),
            dhemi: Default::default(),
            tpnf: -1,
            vnf: Default::default(),
            digval: Default::default(),
            dhrecbto: Default::default(),
            nprot: Default::default(),
            csitnfe: Default::default(),
        }
    }
}

impl ResNFe {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn versao(&self) -> &str {
        &self.versao
    }

    pub fn set_versao(&mut self, versao: impl Into<String>) {
        self.versao = versao.into();
    }

    pub fn chnfe(&self) -> &str {
        &self.chnfe
    }

    pub fn set_chnfe(&mut self, chnfe: impl Into<String>) {
        self.chnfe = chnfe.into();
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

    pub fn xnome(&self) -> &str {
        &self.xnome
    }

    pub fn set_xnome(&mut self, xnome: impl Into<String>) {
        self.xnome = xnome.into();
    }

    pub fn ie(&self) -> &str {
        &self.ie
    }

    pub fn set_ie(&mut self, ie: impl Into<String>) {
        self.ie = ie.into();
    }

    pub fn dhemi(&self) -> Option<&str> {
        self.dhemi.as_deref()
    }

    pub fn set_dhemi(&mut self, dhemi: Option<String>) {
        self.dhemi = dhemi;
    }

    pub fn tpnf(&self) -> i32 {
        self.tpnf
    }

    pub fn set_tpnf(&mut self, tpnf: i32) {
        self.tpnf = tpnf;
    }

    pub fn vnf(&self) -> f64 {
        self.vnf
    }

    pub fn set_vnf(&mut self, vnf: f64) {
        self.vnf = vnf;
    }

    pub fn digval(&self) -> &str {
        &self.digval
    }

    pub fn set_digval(&mut self, digval: impl Into<String>) {
        self.digval = digval.into();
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

    pub fn csitnfe(&self) -> i32 {
        self.csitnfe
    }

    pub fn set_csitnfe(&mut self, csitnfe: i32) {
        self.csitnfe = csitnfe;
    }
}

#[derive(Debug, Clone, Default)]
pub struct ResEvento {
    versao: String,
    corgao: i32,
    cnpj: String,
    cpf: String,
    chnfe: String,
    dhevento: Option<String>,
    tpevento: i32,
    nseqevento: i32,
    xevento: String,
    dhrecbto: Option<String>,
    nprot: String,
}

impl ResEvento {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn versao(&self) -> &str {
        &self.versao
    }

    pub fn set_versao(&mut self, versao: impl Into<String>) {
        self.versao = versao.into();
    }

    pub fn corgao(&self) -> i32 {
        self.corgao
    }

    pub fn set_corgao(&mut self, corgao: i32) {
        self.corgao = corgao;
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

    pub fn tpevento(&self) -> i32 {
        self.tpevento
    }

    pub fn set_tpevento(&mut self, tpevento: i32) {
        self.tpevento = tpevento;
    }

    pub fn nseqevento(&self) -> i32 {
        self.nseqevento
    }

    pub fn set_nseqevento(&mut self, nseqevento: i32) {
        self.nseqevento = nseqevento;
    }

    pub fn xevento(&self) -> &str {
        &self.xevento
    }

    pub fn set_xevento(&mut self, xevento: impl Into<String>) {
        self.xevento = xevento.into();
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

/// Documento do lote. O grupo preenchido corresponde ao tipo do documento.
#[derive(Debug, Clone, Default)]
pub struct DocZip {
    pub resnfe: Option<ResNFe>,
    pub resevento: Option<ResEvento>,
    pub proceventonfe: Option<ProcEventoNFe>,
    pub procnfe: Option<Box<Nfe>>,
    nsu: String,
    schema: String,
    zip: String,
    xml: String,
}

impl DocZip {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nsu(&self) -> &str {
        &self.nsu
    }

    pub fn set_nsu(&mut self, nsu: impl Into<String>) {
        self.nsu = nsu.into();
    }

    pub fn schema(&self) -> &str {
        &self.schema
    }

    pub fn set_schema(&mut self, schema: impl Into<String>) {
        self.schema = schema.into();
    }

    /// Base64 recebido.
    pub fn zip(&self) -> &str {
        &self.zip
    }

    pub fn set_zip(&mut self, zip: impl Into<String>) {
        self.zip = zip.into();
    }

    /// XML descompactado, inclusive para schemas novos.
    pub fn xml(&self) -> &str {
        &self.xml
    }

    pub fn set_xml(&mut self, xml: impl Into<String>) {
        self.xml = xml.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct LoteDistDFeInt {
    pub doczip: Container<DocZip>,
}

impl LoteDistDFeInt {
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[derive(Debug, Clone, Default)]
pub struct RetDistDFeInt {
    pub lotedistdfeint: LoteDistDFeInt,
    versao: String,
    tpamb: TpAmb,
    veraplic: String,
    cstat: i32,
    xmotivo: String,
    dhresp: Option<String>,
    ultnsu: String,
    maxnsu: String,
}

impl RetDistDFeInt {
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

    pub fn dhresp(&self) -> Option<&str> {
        self.dhresp.as_deref()
    }

    pub fn set_dhresp(&mut self, dhresp: Option<String>) {
        self.dhresp = dhresp;
    }

    pub fn ultnsu(&self) -> &str {
        &self.ultnsu
    }

    pub fn set_ultnsu(&mut self, ultnsu: impl Into<String>) {
        self.ultnsu = ultnsu.into();
    }

    pub fn maxnsu(&self) -> &str {
        &self.maxnsu
    }

    pub fn set_maxnsu(&mut self, maxnsu: impl Into<String>) {
        self.maxnsu = maxnsu.into();
    }
}

/// Distribuição dos documentos fiscais de interesse do CNPJ ou CPF.
#[derive(Debug, Clone, Default)]
pub struct NFeDistribuicaoDFe {
    pub distdfeint: DistDFeInt,
    pub retdistdfeint: RetDistDFeInt,
    erro: String,
}

impl NFeDistribuicaoDFe {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn erro(&self) -> &str {
        &self.erro
    }

    fn concluir<T>(&mut self, resultado: Result<T, String>) -> Option<T> {
        self.erro.clear();
        resultado.map_err(|erro| self.erro = erro).ok()
    }

    /// Monta e valida o pedido. Em caso de falha, o motivo fica em [`Self::erro`].
    pub fn gerar_xml(&mut self, config: &ConfigNFe) -> Option<String> {
        let resultado = self.distdfeint.gerar(config);
        self.concluir(resultado)
    }

    /// Lê o `retDistDFeInt`, isolado ou dentro da resposta SOAP.
    pub fn ler_retorno(&mut self, xml: &str) -> bool {
        self.retdistdfeint.clear();
        let resultado = extrair_elemento(xml, "retDistDFeInt").and_then(|xml| ler(&xml));
        match self.concluir(resultado) {
            Some(retorno) => {
                self.retdistdfeint = retorno;
                true
            }
            None => false,
        }
    }

    /// Consulta o Ambiente Nacional. O resultado fica em `retdistdfeint`.
    pub fn consultar(&mut self, config: &ConfigNFe) -> bool {
        self.retdistdfeint.clear();
        let ambiente = self.distdfeint.ambiente(config);
        let servico = Servico::new(config, WebServicesNF::NFeDistribuicaoDFe);
        let resultado = self
            .distdfeint
            .gerar(config)
            .and_then(|xml| servico.enviar_no_ambiente(&xml, "retDistDFeInt", ambiente));
        match self.concluir(resultado) {
            Some(retorno) => self.ler_retorno(&retorno),
            None => false,
        }
    }
}

impl DistDFeInt {
    fn ambiente(&self, config: &ConfigNFe) -> TpAmb {
        match self.tpamb {
            TpAmb::None => config.webservices.tpamb(),
            ambiente => ambiente,
        }
    }

    fn gerar(&self, config: &ConfigNFe) -> Result<String, String> {
        if self.cnpj.is_empty() == self.cpf.is_empty() {
            return Err("Informe somente o CNPJ ou o CPF do interessado.".into());
        }
        let ambiente = self.ambiente(config);
        if !matches!(ambiente, TpAmb::Producao | TpAmb::Homologacao) {
            return Err("Informe o ambiente da distribuição de DF-e.".into());
        }
        if self.versao != "1.00" && self.versao != versao_layout(WebServicesNF::NFeDistribuicaoDFe)
        {
            return Err("Versão de distribuição de DF-e inválida.".into());
        }
        let grupos = [
            ("distNSU", "ultNSU", self.distnsu.ultnsu()),
            ("consNSU", "NSU", self.consnsu.nsu()),
            ("consChNFe", "chNFe", self.conschnfe.chnfe()),
        ];
        let mut preenchidos = grupos.into_iter().filter(|(_, _, valor)| !valor.is_empty());
        let (Some((grupo, campo, valor)), None) = (preenchidos.next(), preenchidos.next()) else {
            return Err("Preencha somente um grupo entre distNSU, consNSU e consChNFe.".into());
        };

        let mut xml = XmlEscritor::new();
        xml.abrir("distDFeInt");
        xml.atributo("xmlns", NAMESPACE_NFE);
        xml.atributo("versao", &self.versao);
        xml.texto("tpAmb", tp_amb_to_str(ambiente));
        if !self.cufautor.is_empty() {
            xml.texto("cUFAutor", &self.cufautor);
        }
        if !self.cnpj.is_empty() {
            xml.texto("CNPJ", &self.cnpj);
        } else {
            xml.texto("CPF", &self.cpf);
        }
        xml.abrir(grupo);
        if campo == "chNFe" {
            xml.texto(campo, valor);
        } else {
            xml.texto(campo, &zeros_a_esquerda(valor, 15));
        }
        let xml = xml.concluir();
        validar(config, &xml, &format!("distDFeInt_v{}.xsd", self.versao))?;
        Ok(xml)
    }
}

fn ler(texto: &str) -> Result<RetDistDFeInt, String> {
    let xml = &mut XmlLeitor::new(texto)?;
    let mut retorno = RetDistDFeInt::default();
    retorno.set_versao(xml.atributo("versao"));
    let mut encontrou_lote = false;
    let mut campos = std::collections::HashMap::new();
    while xml.proximo_inicio() {
        if xml.namespace() != NAMESPACE_NFE {
            xml.pular();
        } else if xml.nome() == "loteDistDFeInt" {
            if encontrou_lote {
                return Err("A resposta contém mais de um loteDistDFeInt.".into());
            }
            encontrou_lote = true;
            let documentos = &mut retorno.lotedistdfeint.doczip;
            while xml.proximo_inicio() {
                if xml.nome() != "docZip" || documentos.count() == 50 {
                    return Err("Lote de distribuição inválido.".into());
                }
                documentos.add_item(ler_doc_zip(xml)?);
            }
            if documentos.is_empty() {
                return Err("Lote de distribuição vazio.".into());
            }
        } else {
            let nome = xml.nome().to_string();
            if campos.insert(nome, xml.ler_texto()).is_some() {
                return Err("Campo duplicado na resposta de distribuição.".into());
            }
        }
    }
    let valor = |nome: &str| campos.get(nome).map(String::as_str).unwrap_or_default();
    retorno.set_tpamb(str_to_tp_amb(valor("tpAmb")));
    retorno.set_veraplic(valor("verAplic"));
    retorno.set_cstat(para_int(valor("cStat")));
    retorno.set_xmotivo(valor("xMotivo"));
    retorno.set_dhresp(ler_data(valor("dhResp")));
    retorno.set_ultnsu(valor("ultNSU"));
    retorno.set_maxnsu(valor("maxNSU"));
    let completo = !retorno.versao().is_empty()
        && retorno.tpamb() != TpAmb::None
        && !retorno.veraplic().is_empty()
        && (100..=999).contains(&retorno.cstat())
        && !retorno.xmotivo().is_empty()
        && retorno.dhresp().is_some()
        // 138: documento localizado.
        && (retorno.cstat() != 138 || encontrou_lote);
    if completo {
        Ok(retorno)
    } else {
        Err("Leiaute de retDistDFeInt inválido.".into())
    }
}

fn ler_doc_zip(xml: &mut XmlLeitor) -> Result<DocZip, String> {
    let mut doc = DocZip::default();
    doc.set_nsu(xml.atributo("NSU"));
    doc.set_schema(xml.atributo("schema"));
    doc.set_zip(xml.ler_texto());
    interpretar(&mut doc).map_err(|motivo| {
        format!(
            "Falha ao interpretar docZip ({}, NSU {}): {motivo}",
            doc.schema(),
            doc.nsu()
        )
    })?;
    Ok(doc)
}

fn interpretar(doc: &mut DocZip) -> Result<(), String> {
    let base64: String = doc.zip.split_ascii_whitespace().collect();
    let gzip = BASE64_STANDARD
        .decode(base64)
        .map_err(|_| "o conteúdo não está em Base64")?;
    let mut conteudo = String::new();
    GzDecoder::new(gzip.as_slice())
        .take(DOCUMENTO_MAXIMO)
        .read_to_string(&mut conteudo)
        .map_err(|_| "o conteúdo não está em GZip")?;

    let xml = &mut XmlLeitor::new(&conteudo)?;
    // O nome do XSD da NF-e processada difere do nome da raiz.
    let tipo = match xml.nome() {
        "nfeProc" => "procNFe",
        nome => nome,
    };
    if xml.namespace() != NAMESPACE_NFE || doc.schema.split('_').next() != Some(tipo) {
        return Err("o documento não corresponde ao schema informado".into());
    }
    match xml.nome() {
        "resNFe" => doc.resnfe = Some(ler_resumo_nfe(xml)),
        "resEvento" => doc.resevento = Some(ler_resumo_evento(xml)),
        "procEventoNFe" => doc.proceventonfe = Some(ler_proc_evento(xml)),
        "nfeProc" => {
            let mut nota = Nfe::default();
            XmlRead::new(&mut nota).importar(&conteudo)?;
            doc.procnfe = Some(Box::new(nota));
        }
        _ => {}
    }
    doc.xml = conteudo;
    Ok(())
}

fn ler_resumo_nfe(xml: &mut XmlLeitor) -> ResNFe {
    let mut res = ResNFe::default();
    res.set_versao(xml.atributo("versao"));
    ler_campos(xml, |nome, valor| match nome {
        "chNFe" => res.set_chnfe(valor),
        "CNPJ" => res.set_cnpj(valor),
        "CPF" => res.set_cpf(valor),
        "xNome" => res.set_xnome(valor),
        "IE" => res.set_ie(valor),
        "dhEmi" => res.set_dhemi(ler_data(&valor)),
        "tpNF" => res.set_tpnf(para_int(&valor)),
        "vNF" => res.set_vnf(para_f64(&valor)),
        "digVal" => res.set_digval(valor),
        "dhRecbto" => res.set_dhrecbto(ler_data(&valor)),
        "nProt" => res.set_nprot(valor),
        "cSitNFe" => res.set_csitnfe(para_int(&valor)),
        _ => {}
    });
    res
}

fn ler_resumo_evento(xml: &mut XmlLeitor) -> ResEvento {
    let mut res = ResEvento::default();
    res.set_versao(xml.atributo("versao"));
    ler_campos(xml, |nome, valor| match nome {
        "cOrgao" => res.set_corgao(para_int(&valor)),
        "CNPJ" => res.set_cnpj(valor),
        "CPF" => res.set_cpf(valor),
        "chNFe" => res.set_chnfe(valor),
        "dhEvento" => res.set_dhevento(ler_data(&valor)),
        "tpEvento" => res.set_tpevento(para_int(&valor)),
        "nSeqEvento" => res.set_nseqevento(para_int(&valor)),
        "xEvento" => res.set_xevento(valor),
        "dhRecbto" => res.set_dhrecbto(ler_data(&valor)),
        "nProt" => res.set_nprot(valor),
        _ => {}
    });
    res
}

#[cfg(test)]
mod testes {
    use std::io::Write;

    use flate2::{Compression, write::GzEncoder};

    use super::*;

    fn zip(xml: &str) -> String {
        let mut gzip = GzEncoder::new(Vec::new(), Compression::fast());
        gzip.write_all(xml.as_bytes()).unwrap();
        BASE64_STANDARD.encode(gzip.finish().unwrap())
    }

    fn retorno(documentos: &str) -> String {
        format!(
            "<retDistDFeInt versao=\"1.01\" xmlns=\"{NAMESPACE_NFE}\"><tpAmb>2</tpAmb>\
             <verAplic>1</verAplic><cStat>138</cStat><xMotivo>Localizado</xMotivo>\
             <dhResp>2026-12-01T10:00:00-03:00</dhResp><ultNSU>2</ultNSU><maxNSU>9</maxNSU>\
             <loteDistDFeInt>{documentos}</loteDistDFeInt></retDistDFeInt>"
        )
    }

    #[test]
    fn le_os_documentos_do_lote() {
        let resumo = format!(
            "<resNFe versao=\"1.01\" xmlns=\"{NAMESPACE_NFE}\"><chNFe>1</chNFe>\
             <xNome>A &amp; B</xNome><vNF>10.50</vNF></resNFe>"
        );
        let novo = format!("<docNovo xmlns=\"{NAMESPACE_NFE}\"/>");
        let xml = retorno(&format!(
            "<docZip NSU=\"1\" schema=\"resNFe_v1.01.xsd\">{}</docZip>\
             <docZip NSU=\"2\" schema=\"docNovo_v1.00.xsd\">{}</docZip>",
            zip(&resumo),
            zip(&novo)
        ));
        let mut dist = NFeDistribuicaoDFe::default();
        assert!(dist.ler_retorno(&xml), "{}", dist.erro());
        let documentos = &dist.retdistdfeint.lotedistdfeint.doczip;
        assert_eq!(documentos.count(), 2);
        let resumo = documentos[0].resnfe.as_ref().unwrap();
        assert_eq!((resumo.xnome(), resumo.vnf()), ("A & B", 10.5));
        // Um schema novo não impede a leitura do lote.
        assert_eq!(documentos[1].xml(), novo);
    }

    #[test]
    fn recusa_documento_que_nao_corresponde_ao_schema() {
        let mut dist = NFeDistribuicaoDFe::default();
        let documento = zip(&format!("<resEvento xmlns=\"{NAMESPACE_NFE}\"/>"));
        for conteudo in [documento.as_str(), "***", "QUJD"] {
            let xml = retorno(&format!(
                "<docZip NSU=\"7\" schema=\"resNFe_v1.01.xsd\">{conteudo}</docZip>"
            ));
            assert!(!dist.ler_retorno(&xml));
            assert!(dist.erro().contains("NSU 7"));
        }
        assert!(!dist.ler_retorno(&retorno("")));
    }
}
