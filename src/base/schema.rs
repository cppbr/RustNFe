// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

//! Validação de XML contra os schemas XSD da SEFAZ.
//!
//! Cobre os recursos de XSD 1.0 usados nos schemas da NF-e. Um recurso não coberto é recusado ao
//! carregar o schema, em vez de deixar passar um XML sem validar.

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
    time::SystemTime,
};

use base64::{Engine, engine::general_purpose::STANDARD};
use regex::Regex;
use roxmltree::{Document, Node};

const XSD: &str = "http://www.w3.org/2001/XMLSchema";
const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";
const ILIMITADO: usize = usize::MAX;

/// Namespace e nome local.
type Nome = (String, String);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Primitivo {
    Texto,
    Colapsado,
    Id,
    Base64,
    Inteiro,
    InteiroCurto,
    Decimal,
    Data,
    DataHora,
    AnoMes,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Espacos {
    Preservar,
    Substituir,
    Colapsar,
}

#[derive(Debug)]
struct Padrao {
    /// Padrões da mesma restrição são alternativas.
    fontes: Vec<String>,
    regex: OnceLock<Result<Vec<Regex>, String>>,
}

#[derive(Debug, Clone)]
struct Simples {
    primitivo: Primitivo,
    espacos: Espacos,
    padroes: Vec<Arc<Padrao>>,
    enumeracoes: Vec<Vec<String>>,
    minimo: usize,
    maximo: usize,
    menor: Option<f64>,
    maior: Option<f64>,
}

#[derive(Debug, Clone)]
struct Atributo {
    nome: Nome,
    tipo: usize,
    obrigatorio: bool,
    fixo: Option<String>,
}

#[derive(Debug, Clone, Default)]
struct Complexo {
    conteudo: Option<Particula>,
    texto: Option<usize>,
    misto: bool,
    atributos: Vec<Atributo>,
    qualquer_atributo: bool,
}

#[derive(Debug)]
enum Tipo {
    Pendente,
    Qualquer,
    Simples(Simples),
    Complexo(Complexo),
}

#[derive(Debug, Clone)]
struct Particula {
    minimo: usize,
    maximo: usize,
    termo: Termo,
}

#[derive(Debug, Clone)]
enum Termo {
    Elemento(Arc<Elemento>),
    Sequencia(Vec<Particula>),
    Escolha(Vec<Particula>),
    /// `strict` exige a declaração do elemento. Os demais validam só o que for conhecido.
    Qualquer {
        estrito: bool,
        outro_que: Option<String>,
    },
}

#[derive(Debug)]
struct Elemento {
    nome: Nome,
    tipo: usize,
    unicos: Vec<Unico>,
}

#[derive(Debug)]
struct Unico {
    passos: Vec<String>,
    descendentes: bool,
    atributo: String,
}

/// Schema interpretado, com os arquivos que ele inclui.
#[derive(Debug, Default)]
pub(crate) struct Schema {
    tipos: Vec<Tipo>,
    globais: HashMap<Nome, Arc<Elemento>>,
    arquivos: Vec<(PathBuf, Option<Marca>)>,
}

struct Carga {
    /// Texto e namespace de cada arquivo, na ordem de leitura.
    arquivos: Vec<(PathBuf, String, Option<String>)>,
}

impl Carga {
    fn ler(&mut self, caminho: &Path, alvo: Option<String>) -> Result<(), String> {
        let caminho = fs::canonicalize(caminho)
            .map_err(|erro| format!("Erro ao ler {}: {erro}", nome_arquivo(caminho)))?;
        let bytes = fs::read(&caminho)
            .map_err(|erro| format!("Erro ao ler {}: {erro}", nome_arquivo(&caminho)))?;
        let texto = decodificar(&bytes);
        let documento = Document::parse(&texto)
            .map_err(|erro| format!("Schema {} inválido: {erro}", nome_arquivo(&caminho)))?;
        let raiz = documento.root_element();
        let namespace = raiz
            .attribute("targetNamespace")
            .map(str::to_string)
            .or(alvo);
        if self
            .arquivos
            .iter()
            .any(|(lido, _, ns)| *lido == caminho && *ns == namespace)
        {
            return Ok(());
        }
        let mut incluidos = Vec::new();
        for no in raiz.children().filter(Node::is_element) {
            let nome = no.tag_name().name();
            if !matches!(nome, "include" | "import") {
                continue;
            }
            if let Some(local) = no.attribute("schemaLocation") {
                let alvo = (nome == "include").then(|| namespace.clone()).flatten();
                incluidos.push((caminho.with_file_name(local), alvo));
            }
        }
        self.arquivos.push((caminho, texto.clone(), namespace));
        for (local, alvo) in incluidos {
            self.ler(&local, alvo)?;
        }
        Ok(())
    }
}

fn nome_arquivo(caminho: &Path) -> String {
    caminho
        .file_name()
        .map(|nome| nome.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Schemas antigos podem estar em ISO-8859-1.
fn decodificar(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    match std::str::from_utf8(bytes) {
        Ok(texto) => texto.to_string(),
        Err(_) => bytes.iter().map(|byte| char::from(*byte)).collect(),
    }
}

/// Transforma as declarações dos arquivos em tipos indexados.
struct Compilador<'a, 'i> {
    schema: Schema,
    tipos: HashMap<(&'static str, Nome), Node<'a, 'i>>,
    elementos: HashMap<Nome, Node<'a, 'i>>,
    grupos: HashMap<Nome, Node<'a, 'i>>,
    alvos: Vec<Option<String>>,
    raizes: Vec<Node<'a, 'i>>,
    prontos: HashMap<Nome, usize>,
}

impl<'a, 'i> Compilador<'a, 'i> {
    fn alvo(&self, no: Node) -> String {
        let documento = std::ptr::from_ref(no.document().input_text());
        self.raizes
            .iter()
            .position(|raiz| std::ptr::eq(raiz.document().input_text(), documento))
            .and_then(|i| self.alvos[i].clone())
            .unwrap_or_default()
    }

    fn resolver(&self, no: Node, nome: &str) -> Nome {
        let (prefixo, local) = match nome.split_once(':') {
            Some((prefixo, local)) => (Some(prefixo), local),
            None => (None, nome),
        };
        let namespace = match no.lookup_namespace_uri(prefixo) {
            Some(uri) if !uri.is_empty() => uri.to_string(),
            // Arquivo sem targetNamespace assume o namespace de quem o inclui.
            _ => self.alvo(no),
        };
        (namespace, local.to_string())
    }

    fn novo(&mut self, tipo: Tipo) -> usize {
        self.schema.tipos.push(tipo);
        self.schema.tipos.len() - 1
    }

    fn tipo_nomeado(&mut self, nome: Nome) -> Result<usize, String> {
        if let Some(&indice) = self.prontos.get(&nome) {
            return Ok(indice);
        }
        if nome.0 == XSD {
            let tipo = if nome.1 == "anyType" {
                Tipo::Qualquer
            } else {
                Tipo::Simples(embutido(&nome.1)?)
            };
            let indice = self.novo(tipo);
            self.prontos.insert(nome, indice);
            return Ok(indice);
        }
        // O índice é reservado antes para aceitar tipos recursivos.
        let indice = self.novo(Tipo::Pendente);
        self.prontos.insert(nome.clone(), indice);
        let tipo = if let Some(&no) = self.tipos.get(&("simpleType", nome.clone())) {
            Tipo::Simples(self.simples(no)?)
        } else if let Some(&no) = self.tipos.get(&("complexType", nome.clone())) {
            Tipo::Complexo(self.complexo(no)?)
        } else {
            return Err(format!("Tipo {} não declarado no schema.", nome.1));
        };
        self.schema.tipos[indice] = tipo;
        Ok(indice)
    }

    /// Tipo de um elemento ou atributo: pelo nome, declarado dentro dele ou `xs:anyType`.
    fn tipo_de(&mut self, no: Node<'a, 'i>) -> Result<usize, String> {
        if let Some(nome) = no.attribute("type") {
            return self.tipo_nomeado(self.resolver(no, nome));
        }
        for filho in elementos(no) {
            match filho.tag_name().name() {
                "simpleType" => {
                    let tipo = Tipo::Simples(self.simples(filho)?);
                    return Ok(self.novo(tipo));
                }
                "complexType" => {
                    let tipo = Tipo::Complexo(self.complexo(filho)?);
                    return Ok(self.novo(tipo));
                }
                _ => {}
            }
        }
        Ok(self.novo(Tipo::Qualquer))
    }

    fn simples(&mut self, no: Node<'a, 'i>) -> Result<Simples, String> {
        let restricao = elementos(no)
            .find(|filho| filho.tag_name().name() == "restriction")
            .ok_or("Tipo simples sem restriction não é aceito.")?;
        let indice = if let Some(base) = restricao.attribute("base") {
            self.tipo_nomeado(self.resolver(restricao, base))?
        } else {
            self.tipo_de(restricao)?
        };
        let Tipo::Simples(base) = &self.schema.tipos[indice] else {
            return Err("Restrição de um tipo que não é simples.".into());
        };
        let mut tipo = base.clone();
        let mut padroes = Vec::new();
        let mut enumeracao = Vec::new();
        for faceta in elementos(restricao) {
            let valor = faceta.attribute("value").unwrap_or_default();
            let numero = || -> Result<usize, String> {
                valor
                    .parse()
                    .map_err(|_| format!("Tamanho inválido no schema: {valor}"))
            };
            let limite = || -> Result<Option<f64>, String> {
                ordinal(valor)
                    .map(Some)
                    .ok_or_else(|| format!("Limite inválido no schema: {valor}"))
            };
            match faceta.tag_name().name() {
                "pattern" => padroes.push(valor.to_string()),
                "enumeration" => enumeracao.push(valor.to_string()),
                "minLength" => tipo.minimo = numero()?,
                "maxLength" => tipo.maximo = numero()?,
                "length" => {
                    tipo.minimo = numero()?;
                    tipo.maximo = tipo.minimo;
                }
                "minInclusive" => tipo.menor = limite()?,
                "maxInclusive" => tipo.maior = limite()?,
                "whiteSpace" => {
                    tipo.espacos = match valor {
                        "collapse" => Espacos::Colapsar,
                        "replace" => Espacos::Substituir,
                        _ => Espacos::Preservar,
                    }
                }
                "annotation" | "simpleType" => {}
                outra => return Err(format!("Restrição {outra} não é aceita no schema.")),
            }
        }
        if !padroes.is_empty() {
            tipo.padroes.push(Arc::new(Padrao {
                fontes: padroes,
                regex: OnceLock::new(),
            }));
        }
        if !enumeracao.is_empty() {
            tipo.enumeracoes.push(enumeracao);
        }
        Ok(tipo)
    }

    fn complexo(&mut self, no: Node<'a, 'i>) -> Result<Complexo, String> {
        let mut tipo = Complexo {
            misto: no.attribute("mixed") == Some("true"),
            ..Complexo::default()
        };
        for filho in elementos(no) {
            match filho.tag_name().name() {
                "simpleContent" => {
                    let extensao = elementos(filho)
                        .find(|item| item.tag_name().name() == "extension")
                        .ok_or("simpleContent sem extension não é aceito.")?;
                    let base = extensao.attribute("base").unwrap_or_default();
                    tipo.texto = Some(self.tipo_nomeado(self.resolver(extensao, base))?);
                    for item in elementos(extensao) {
                        self.atributo(item, &mut tipo)?;
                    }
                }
                "sequence" | "choice" | "group" => {
                    tipo.conteudo = Some(self.particula(filho)?);
                }
                _ => self.atributo(filho, &mut tipo)?,
            }
        }
        Ok(tipo)
    }

    fn atributo(&mut self, no: Node<'a, 'i>, tipo: &mut Complexo) -> Result<(), String> {
        match no.tag_name().name() {
            "attribute" => {
                let nome = no
                    .attribute("name")
                    .ok_or("Atributo por referência não é aceito no schema.")?;
                let atributo = Atributo {
                    nome: (String::new(), nome.to_string()),
                    tipo: self.tipo_de(no)?,
                    obrigatorio: no.attribute("use") == Some("required"),
                    fixo: no.attribute("fixed").map(str::to_string),
                };
                if no.attribute("use") != Some("prohibited") {
                    tipo.atributos.push(atributo);
                }
            }
            "anyAttribute" => tipo.qualquer_atributo = true,
            "annotation" => {}
            outro => return Err(format!("Elemento {outro} não é aceito no schema.")),
        }
        Ok(())
    }

    fn particula(&mut self, no: Node<'a, 'i>) -> Result<Particula, String> {
        let ocorrencias = |nome: &str| match no.attribute(nome) {
            None => Ok(1),
            Some("unbounded") => Ok(ILIMITADO),
            Some(valor) => valor
                .parse()
                .map_err(|_| format!("Ocorrência inválida no schema: {valor}")),
        };
        let termo = match no.tag_name().name() {
            "element" => Termo::Elemento(self.elemento(no)?),
            "sequence" => Termo::Sequencia(self.particulas(no)?),
            "choice" => Termo::Escolha(self.particulas(no)?),
            "group" => {
                let nome = self.resolver(no, no.attribute("ref").unwrap_or_default());
                let grupo = *self
                    .grupos
                    .get(&nome)
                    .ok_or_else(|| format!("Grupo {} não declarado no schema.", nome.1))?;
                Termo::Sequencia(self.particulas(grupo)?)
            }
            "any" => Termo::Qualquer {
                estrito: no.attribute("processContents").unwrap_or("strict") == "strict",
                outro_que: (no.attribute("namespace") == Some("##other")).then(|| self.alvo(no)),
            },
            outro => return Err(format!("Elemento {outro} não é aceito no schema.")),
        };
        Ok(Particula {
            minimo: ocorrencias("minOccurs")?,
            maximo: ocorrencias("maxOccurs")?,
            termo,
        })
    }

    fn particulas(&mut self, no: Node<'a, 'i>) -> Result<Vec<Particula>, String> {
        elementos(no)
            .filter(|filho| filho.tag_name().name() != "annotation")
            .map(|filho| self.particula(filho))
            .collect()
    }

    fn elemento(&mut self, no: Node<'a, 'i>) -> Result<Arc<Elemento>, String> {
        if let Some(referencia) = no.attribute("ref") {
            return self.global(self.resolver(no, referencia));
        }
        let mut unicos = Vec::new();
        for filho in elementos(no) {
            match filho.tag_name().name() {
                "unique" => unicos.push(unico(filho)?),
                "annotation" | "simpleType" | "complexType" => {}
                outro => return Err(format!("Elemento {outro} não é aceito no schema.")),
            }
        }
        let nome = no.attribute("name").unwrap_or_default().to_string();
        Ok(Arc::new(Elemento {
            nome: (self.alvo(no), nome),
            tipo: self.tipo_de(no)?,
            unicos,
        }))
    }

    fn global(&mut self, nome: Nome) -> Result<Arc<Elemento>, String> {
        if let Some(elemento) = self.schema.globais.get(&nome) {
            return Ok(elemento.clone());
        }
        let no = *self
            .elementos
            .get(&nome)
            .ok_or_else(|| format!("Elemento {} não declarado no schema.", nome.1))?;
        let elemento = self.elemento(no)?;
        self.schema.globais.insert(nome, elemento.clone());
        Ok(elemento)
    }
}

fn elementos<'a, 'i>(no: Node<'a, 'i>) -> impl Iterator<Item = Node<'a, 'i>> {
    no.children().filter(Node::is_element)
}

fn unico(no: Node) -> Result<Unico, String> {
    let xpath = |nome: &str| {
        elementos(no)
            .find(|filho| filho.tag_name().name() == nome)
            .and_then(|filho| filho.attribute("xpath"))
            .unwrap_or_default()
    };
    let seletor = xpath("selector");
    let descendentes = seletor.starts_with(".//");
    let passos = seletor
        .trim_start_matches('.')
        .trim_start_matches('/')
        .split('/')
        .map(|passo| passo.rsplit(':').next().unwrap_or(passo).to_string())
        .collect();
    let atributo = xpath("field")
        .strip_prefix('@')
        .ok_or("Chave única por elemento não é aceita no schema.")?;
    Ok(Unico {
        passos,
        descendentes,
        atributo: atributo.to_string(),
    })
}

fn embutido(nome: &str) -> Result<Simples, String> {
    let primitivo = match nome {
        "string" | "normalizedString" | "anySimpleType" => Primitivo::Texto,
        "token" | "anyURI" => Primitivo::Colapsado,
        "ID" | "NCName" => Primitivo::Id,
        "base64Binary" => Primitivo::Base64,
        "integer" => Primitivo::Inteiro,
        "unsignedShort" => Primitivo::InteiroCurto,
        "decimal" => Primitivo::Decimal,
        "date" => Primitivo::Data,
        "dateTime" => Primitivo::DataHora,
        "gYearMonth" => Primitivo::AnoMes,
        _ => return Err(format!("Tipo xs:{nome} não é aceito no schema.")),
    };
    Ok(Simples {
        primitivo,
        espacos: match nome {
            "string" | "anySimpleType" => Espacos::Preservar,
            "normalizedString" => Espacos::Substituir,
            _ => Espacos::Colapsar,
        },
        padroes: Vec::new(),
        enumeracoes: Vec::new(),
        minimo: 0,
        maximo: ILIMITADO,
        menor: None,
        maior: None,
    })
}

/// Converte a expressão do XSD, que casa sempre o texto inteiro, para a sintaxe da `regex`.
fn converter_padrao(fonte: &str) -> String {
    let mut saida = String::from("^(?:");
    let mut classe = false;
    let mut caracteres = fonte.chars().peekable();
    while let Some(c) = caracteres.next() {
        match c {
            '\\' => {
                saida.push(c);
                saida.extend(caracteres.next());
            }
            '[' if !classe => {
                classe = true;
                saida.push(c);
                if caracteres.peek() == Some(&'^') {
                    saida.extend(caracteres.next());
                }
            }
            ']' if classe => {
                classe = false;
                saida.push(c);
            }
            '[' | '&' | '~' if classe => {
                saida.push('\\');
                saida.push(c);
            }
            '^' | '$' if !classe => {
                saida.push('\\');
                saida.push(c);
            }
            _ => saida.push(c),
        }
    }
    saida.push_str(")$");
    saida
}

impl Padrao {
    fn aceita(&self, valor: &str) -> Result<bool, String> {
        let regex = self.regex.get_or_init(|| {
            self.fontes
                .iter()
                .map(|fonte| {
                    regex::RegexBuilder::new(&converter_padrao(fonte))
                        .size_limit(64 << 20)
                        .build()
                        .map_err(|_| format!("Expressão inválida no schema: {fonte}"))
                })
                .collect()
        });
        match regex {
            Ok(regex) => Ok(regex.iter().any(|regex| regex.is_match(valor))),
            Err(erro) => Err(erro.clone()),
        }
    }
}

impl Simples {
    fn validar(&self, texto: &str) -> Result<(), String> {
        let valor = match self.espacos {
            Espacos::Preservar => texto.to_string(),
            Espacos::Substituir => texto.replace(['\t', '\n', '\r'], " "),
            Espacos::Colapsar => texto.split_ascii_whitespace().collect::<Vec<_>>().join(" "),
        };
        let tamanho = self
            .conferir_primitivo(&valor)
            .ok_or_else(|| format!("o valor '{}' não é do tipo esperado", resumir(&valor)))?;
        if tamanho < self.minimo {
            return Err(format!(
                "o valor '{}' tem tamanho {tamanho}, menor que o mínimo de {}",
                resumir(&valor),
                self.minimo
            ));
        }
        if tamanho > self.maximo {
            return Err(format!(
                "o valor '{}' tem tamanho {tamanho}, maior que o máximo de {}",
                resumir(&valor),
                self.maximo
            ));
        }
        for enumeracao in &self.enumeracoes {
            if !enumeracao.contains(&valor) {
                return Err(format!(
                    "o valor '{}' não está entre os aceitos: {}",
                    resumir(&valor),
                    resumir(&enumeracao.join(", "))
                ));
            }
        }
        for padrao in &self.padroes {
            if !padrao.aceita(&valor)? {
                return Err(format!(
                    "o valor '{}' não atende ao padrão '{}'",
                    resumir(&valor),
                    resumir(&padrao.fontes.join("|"))
                ));
            }
        }
        if self.menor.is_some() || self.maior.is_some() {
            let numero = ordinal(&valor).unwrap_or(f64::NAN);
            let dentro = self.menor.is_none_or(|menor| numero >= menor)
                && self.maior.is_none_or(|maior| numero <= maior);
            if !dentro {
                return Err(format!("o valor '{valor}' está fora da faixa aceita"));
            }
        }
        Ok(())
    }

    /// Tamanho do valor para as restrições, ou `None` quando ele não é do tipo.
    fn conferir_primitivo(&self, valor: &str) -> Option<usize> {
        let digitos =
            |texto: &str| !texto.is_empty() && texto.bytes().all(|byte| byte.is_ascii_digit());
        let sem_sinal = valor.strip_prefix(['+', '-']).unwrap_or(valor);
        let valido = match self.primitivo {
            Primitivo::Texto | Primitivo::Colapsado => true,
            Primitivo::Id => {
                valor
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_alphabetic() || c == '_')
                    && valor
                        .chars()
                        .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.'))
            }
            Primitivo::Base64 => {
                let compacto: String = valor.split_ascii_whitespace().collect();
                return STANDARD.decode(compacto).ok().map(|bytes| bytes.len());
            }
            Primitivo::Inteiro => digitos(sem_sinal),
            Primitivo::InteiroCurto => valor.parse::<u16>().is_ok(),
            Primitivo::Decimal => {
                let (inteiro, fracao) = sem_sinal.split_once('.').unwrap_or((sem_sinal, ""));
                !(inteiro.is_empty() && fracao.is_empty())
                    && (inteiro.is_empty() || digitos(inteiro))
                    && (fracao.is_empty() || digitos(fracao))
            }
            Primitivo::Data => chrono::NaiveDate::parse_from_str(valor, "%Y-%m-%d").is_ok(),
            Primitivo::DataHora => {
                chrono::DateTime::parse_from_rfc3339(valor).is_ok()
                    || chrono::NaiveDateTime::parse_from_str(valor, "%Y-%m-%dT%H:%M:%S%.f").is_ok()
            }
            Primitivo::AnoMes => {
                chrono::NaiveDate::parse_from_str(&format!("{valor}-01"), "%Y-%m-%d").is_ok()
            }
        };
        valido.then(|| valor.chars().count())
    }
}

/// Valor comparável de um número ou de um ano e mês (`AAAA-MM`).
fn ordinal(valor: &str) -> Option<f64> {
    if let Ok(numero) = valor.parse() {
        return Some(numero);
    }
    let (ano, mes) = valor.split_once('-')?;
    let (ano, mes): (f64, f64) = (ano.parse().ok()?, mes.parse().ok()?);
    Some(ano * 12.0 + mes)
}

fn resumir(texto: &str) -> String {
    if texto.chars().count() <= 120 {
        return texto.to_string();
    }
    texto.chars().take(120).chain("...".chars()).collect()
}

impl Particula {
    fn pode_ser_vazia(&self) -> bool {
        self.minimo == 0
            || match &self.termo {
                Termo::Elemento(_) | Termo::Qualquer { .. } => false,
                Termo::Sequencia(itens) => itens.iter().all(Self::pode_ser_vazia),
                Termo::Escolha(itens) => itens.is_empty() || itens.iter().any(Self::pode_ser_vazia),
            }
    }

    fn comeca_com(&self, no: Node) -> bool {
        match &self.termo {
            Termo::Elemento(elemento) => mesmo_nome(no, &elemento.nome),
            Termo::Qualquer { outro_que, .. } => outro_que
                .as_ref()
                .is_none_or(|ns| no.tag_name().namespace().unwrap_or_default() != ns),
            Termo::Escolha(itens) => itens.iter().any(|item| item.comeca_com(no)),
            Termo::Sequencia(itens) => {
                for item in itens {
                    if item.comeca_com(no) {
                        return true;
                    }
                    if !item.pode_ser_vazia() {
                        return false;
                    }
                }
                false
            }
        }
    }

    /// Elementos que podem vir primeiro, para a mensagem de erro.
    fn esperados(&self, lista: &mut Vec<String>) {
        match &self.termo {
            Termo::Elemento(elemento) => {
                if !lista.contains(&elemento.nome.1) {
                    lista.push(elemento.nome.1.clone());
                }
            }
            Termo::Qualquer { .. } => lista.push("qualquer elemento".into()),
            Termo::Escolha(itens) => itens.iter().for_each(|item| item.esperados(lista)),
            Termo::Sequencia(itens) => {
                for item in itens {
                    item.esperados(lista);
                    if !item.pode_ser_vazia() {
                        break;
                    }
                }
            }
        }
    }
}

fn mesmo_nome(no: Node, nome: &Nome) -> bool {
    no.tag_name().name() == nome.1 && no.tag_name().namespace().unwrap_or_default() == nome.0
}

impl Schema {
    pub fn carregar(caminho: &Path) -> Result<Self, String> {
        let mut carga = Carga {
            arquivos: Vec::new(),
        };
        carga.ler(caminho, None)?;
        let documentos = carga
            .arquivos
            .iter()
            .map(|(_, texto, _)| Document::parse(texto).map_err(|erro| erro.to_string()))
            .collect::<Result<Vec<_>, _>>()?;

        let mut compilador = Compilador {
            schema: Self::default(),
            tipos: HashMap::new(),
            elementos: HashMap::new(),
            grupos: HashMap::new(),
            alvos: carga.arquivos.iter().map(|item| item.2.clone()).collect(),
            raizes: documentos.iter().map(Document::root_element).collect(),
            prontos: HashMap::new(),
        };
        let mut globais = Vec::new();
        for (documento, (_, _, alvo)) in documentos.iter().zip(&carga.arquivos) {
            for no in elementos(documento.root_element()) {
                let nome = (
                    alvo.clone().unwrap_or_default(),
                    no.attribute("name").unwrap_or_default().to_string(),
                );
                match no.tag_name().name() {
                    "simpleType" => {
                        compilador.tipos.insert(("simpleType", nome), no);
                    }
                    "complexType" => {
                        compilador.tipos.insert(("complexType", nome), no);
                    }
                    "group" => {
                        compilador.grupos.insert(nome, no);
                    }
                    "element" => {
                        globais.push(nome.clone());
                        compilador.elementos.insert(nome, no);
                    }
                    "include" | "import" | "annotation" => {}
                    outro => return Err(format!("Elemento {outro} não é aceito no schema.")),
                }
            }
        }
        for nome in globais {
            compilador.global(nome)?;
        }
        compilador.schema.arquivos = carga
            .arquivos
            .iter()
            .map(|(arquivo, _, _)| (arquivo.clone(), marca(arquivo)))
            .collect();
        Ok(compilador.schema)
    }

    /// Valida o documento e devolve a primeira divergência.
    pub fn validar(&self, xml: &str) -> Result<(), String> {
        let documento =
            Document::parse(xml).map_err(|erro| format!("Falha ao interpretar o XML: {erro}"))?;
        let raiz = documento.root_element();
        let elemento = self.declarado(raiz).ok_or_else(|| {
            format!(
                "o elemento {} não está declarado no schema",
                raiz.tag_name().name()
            )
        })?;
        self.elemento(raiz, elemento)?;
        let mut ids = HashSet::new();
        for no in raiz.descendants() {
            if let Some(id) = no.attribute("Id")
                && !ids.insert(id)
            {
                return Err(format!("{}: o Id '{id}' está repetido.", caminho_do(no)));
            }
        }
        Ok(())
    }

    fn declarado(&self, no: Node) -> Option<&Elemento> {
        let nome = (
            no.tag_name().namespace().unwrap_or_default().to_string(),
            no.tag_name().name().to_string(),
        );
        self.globais.get(&nome).map(Arc::as_ref)
    }

    fn elemento(&self, no: Node, elemento: &Elemento) -> Result<(), String> {
        let falha = |motivo: String| Err(format!("{}: {motivo}.", caminho_do(no)));
        match &self.tipos[elemento.tipo] {
            Tipo::Qualquer => {}
            Tipo::Pendente => return falha("tipo não resolvido no schema".into()),
            Tipo::Simples(simples) => {
                if let Some(atributo) = no.attributes().find(|a| a.namespace() != Some(XSI)) {
                    return falha(format!("atributo {} não esperado", atributo.name()));
                }
                if elementos(no).next().is_some() {
                    return falha("não aceita outros elementos".into());
                }
                if let Err(motivo) = simples.validar(&texto_de(no)) {
                    return falha(motivo);
                }
            }
            Tipo::Complexo(complexo) => self.complexo(no, complexo)?,
        }
        for unico in &elemento.unicos {
            let mut vistos = Vec::new();
            for item in unico.selecionar(no) {
                let Some(valor) = item.attribute(unico.atributo.as_str()) else {
                    continue;
                };
                if vistos.contains(&valor) {
                    return falha(format!(
                        "o atributo {} repete o valor '{valor}'",
                        unico.atributo
                    ));
                }
                vistos.push(valor);
            }
        }
        Ok(())
    }

    fn complexo(&self, no: Node, tipo: &Complexo) -> Result<(), String> {
        let falha = |motivo: String| Err(format!("{}: {motivo}.", caminho_do(no)));
        for atributo in no.attributes() {
            if atributo.namespace() == Some(XSI) {
                continue;
            }
            let namespace = atributo.namespace().unwrap_or_default();
            let declarado = tipo
                .atributos
                .iter()
                .find(|item| item.nome.1 == atributo.name() && item.nome.0 == namespace);
            let Some(declarado) = declarado else {
                if tipo.qualquer_atributo {
                    continue;
                }
                return falha(format!("atributo {} não esperado", atributo.name()));
            };
            if let Tipo::Simples(simples) = &self.tipos[declarado.tipo]
                && let Err(motivo) = simples.validar(atributo.value())
            {
                return falha(format!("no atributo {}, {motivo}", atributo.name()));
            }
            if declarado
                .fixo
                .as_ref()
                .is_some_and(|fixo| fixo != atributo.value())
            {
                return falha(format!(
                    "o atributo {} tem que ser '{}'",
                    atributo.name(),
                    declarado.fixo.as_deref().unwrap_or_default()
                ));
            }
        }
        for declarado in tipo.atributos.iter().filter(|item| item.obrigatorio) {
            if no.attribute(declarado.nome.1.as_str()).is_none() {
                return falha(format!("falta o atributo {}", declarado.nome.1));
            }
        }

        let filhos: Vec<Node> = elementos(no).collect();
        if let Some(texto) = tipo.texto {
            if !filhos.is_empty() {
                return falha("não aceita outros elementos".into());
            }
            if let Tipo::Simples(simples) = &self.tipos[texto]
                && let Err(motivo) = simples.validar(&texto_de(no))
            {
                return falha(motivo);
            }
            return Ok(());
        }
        if !tipo.misto && !texto_de(no).trim().is_empty() {
            return falha("não aceita texto".into());
        }
        let mut posicao = 0;
        if let Some(conteudo) = &tipo.conteudo {
            self.particula(no, conteudo, &filhos, &mut posicao)?;
        }
        if let Some(sobra) = filhos.get(posicao) {
            return Err(format!("{}: elemento não esperado.", caminho_do(*sobra)));
        }
        Ok(())
    }

    /// Consome os filhos que casam com a partícula. O XSD garante que cada elemento só casa com
    /// uma delas, então não é preciso voltar atrás.
    fn particula(
        &self,
        pai: Node,
        particula: &Particula,
        filhos: &[Node],
        posicao: &mut usize,
    ) -> Result<(), String> {
        let mut vezes = 0;
        while vezes < particula.maximo {
            let Some(&filho) = filhos.get(*posicao) else {
                break;
            };
            if !particula.comeca_com(filho) {
                break;
            }
            match &particula.termo {
                Termo::Elemento(elemento) => {
                    self.elemento(filho, elemento)?;
                    *posicao += 1;
                }
                Termo::Qualquer { estrito, .. } => {
                    match self.declarado(filho) {
                        Some(elemento) => self.elemento(filho, elemento)?,
                        None if *estrito => {
                            return Err(format!(
                                "{}: elemento não declarado no schema.",
                                caminho_do(filho)
                            ));
                        }
                        None => {}
                    }
                    *posicao += 1;
                }
                Termo::Sequencia(itens) => {
                    for item in itens {
                        self.particula(pai, item, filhos, posicao)?;
                    }
                }
                Termo::Escolha(itens) => {
                    if let Some(item) = itens.iter().find(|item| item.comeca_com(filho)) {
                        self.particula(pai, item, filhos, posicao)?;
                    }
                }
            }
            vezes += 1;
        }
        if vezes >= particula.minimo || particula.pode_ser_vazia() {
            return Ok(());
        }
        let mut esperados = Vec::new();
        particula.esperados(&mut esperados);
        let esperados = resumir(&esperados.join(", "));
        Err(match filhos.get(*posicao) {
            Some(filho) => format!(
                "{}: elemento não esperado. Esperado: {esperados}.",
                caminho_do(*filho)
            ),
            None => format!("{}: incompleto. Falta: {esperados}.", caminho_do(pai)),
        })
    }
}

impl Unico {
    fn selecionar<'a, 'i>(&self, no: Node<'a, 'i>) -> Vec<Node<'a, 'i>> {
        let casa = |item: &Node, passo: &str| passo == "*" || item.tag_name().name() == passo;
        if self.descendentes {
            return no
                .descendants()
                .skip(1)
                .filter(|item| item.is_element() && casa(item, &self.passos[0]))
                .collect();
        }
        let mut atuais = vec![no];
        for passo in &self.passos {
            atuais = atuais
                .into_iter()
                .flat_map(elementos)
                .filter(|item| casa(item, passo))
                .collect();
        }
        atuais
    }
}

fn texto_de(no: Node) -> String {
    no.children()
        .filter(Node::is_text)
        .filter_map(|filho| filho.text())
        .collect()
}

/// Caminho do elemento desde a raiz, com o índice do item da nota quando houver.
fn caminho_do(no: Node) -> String {
    let mut nomes: Vec<String> = no
        .ancestors()
        .filter(Node::is_element)
        .map(|item| match item.attribute("nItem") {
            Some(indice) => format!("{}[{indice}]", item.tag_name().name()),
            None => item.tag_name().name().to_string(),
        })
        .collect();
    nomes.reverse();
    nomes.join("/")
}

/// Data e tamanho de um arquivo do schema. Muda quando ele é trocado.
type Marca = (Option<SystemTime>, u64);

fn marca(arquivo: &Path) -> Option<Marca> {
    let dados = fs::metadata(arquivo).ok()?;
    Some((dados.modified().ok(), dados.len()))
}

type Cache = Mutex<HashMap<PathBuf, Arc<Schema>>>;

/// Valida o XML com o schema da pasta. O schema interpretado é reaproveitado enquanto os arquivos
/// dele não mudarem.
pub(crate) fn validar_xml(xml: &str, pasta: &Path, arquivo: &str) -> Result<(), String> {
    static CACHE: OnceLock<Cache> = OnceLock::new();
    let caminho = pasta.join(arquivo);
    let cache = CACHE.get_or_init(Cache::default);
    let guardado = cache
        .lock()
        .unwrap_or_else(|erro| erro.into_inner())
        .get(&caminho)
        .cloned()
        .filter(|schema| {
            schema
                .arquivos
                .iter()
                .all(|(arquivo, lida)| marca(arquivo) == *lida)
        });
    let schema = match guardado {
        Some(schema) => schema,
        None => {
            let schema = Arc::new(Schema::carregar(&caminho)?);
            cache
                .lock()
                .unwrap_or_else(|erro| erro.into_inner())
                .insert(caminho, schema.clone());
            schema
        }
    };
    schema.validar(xml)
}

#[cfg(test)]
mod testes {
    use super::*;

    const EXEMPLO: &str = r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"
        xmlns="urn:x" targetNamespace="urn:x" elementFormDefault="qualified">
      <xs:simpleType name="TValor"><xs:restriction base="xs:string">
        <xs:whiteSpace value="preserve"/>
        <xs:pattern value="0|[1-9][0-9]{0,3}"/><xs:pattern value="ISENTO"/>
      </xs:restriction></xs:simpleType>
      <xs:element name="nota"><xs:complexType><xs:sequence>
        <xs:element name="item" maxOccurs="2"><xs:complexType><xs:sequence>
          <xs:choice><xs:element name="CPF" type="TValor"/><xs:element name="CNPJ" type="TValor"/></xs:choice>
          <xs:sequence minOccurs="0"><xs:element name="a" type="TValor"/><xs:element name="b" type="TValor"/></xs:sequence>
        </xs:sequence><xs:attribute name="nItem" use="required"/></xs:complexType></xs:element>
        <xs:element name="obs" minOccurs="0"><xs:simpleType><xs:restriction base="xs:string">
          <xs:minLength value="2"/><xs:maxLength value="4"/></xs:restriction></xs:simpleType></xs:element>
      </xs:sequence></xs:complexType>
      <xs:unique name="u"><xs:selector xpath="./*"/><xs:field xpath="@nItem"/></xs:unique>
      </xs:element></xs:schema>"#;

    fn validar(corpo: &str) -> Result<(), String> {
        let pasta = std::env::temp_dir().join(format!("rustnfe-xsd-{}", std::process::id()));
        fs::create_dir_all(&pasta).unwrap();
        let arquivo = pasta.join("exemplo.xsd");
        if !arquivo.exists() {
            fs::write(&arquivo, EXEMPLO).unwrap();
        }
        Schema::carregar(&arquivo)?.validar(&format!("<nota xmlns=\"urn:x\">{corpo}</nota>"))
    }

    #[test]
    fn valida_estrutura_e_valores() {
        // Um só teste: os casos compartilham o arquivo do schema.
        let item = "<item nItem=\"1\"><CPF>12</CPF></item>";
        assert_eq!(validar(item), Ok(()));
        assert_eq!(validar(&format!("{item}<obs>ção</obs>")), Ok(()));
        assert_eq!(
            validar("<item nItem=\"1\"><CNPJ>ISENTO</CNPJ><a>1</a><b>2</b></item>"),
            Ok(())
        );
        for (corpo, trecho) in [
            ("", "Falta: item"),
            ("<item><CPF>1</CPF></item>", "falta o atributo nItem"),
            (
                "<item nItem=\"1\"><CPF>01</CPF></item>",
                "não atende ao padrão",
            ),
            ("<item nItem=\"1\"/>", "Falta: CPF, CNPJ"),
            (
                "<item nItem=\"1\"><CPF>1</CPF><CNPJ>1</CNPJ></item>",
                "não esperado",
            ),
            ("<item nItem=\"1\"><CPF>1</CPF><a>1</a></item>", "Falta: b"),
            (
                "<item nItem=\"1\" x=\"1\"><CPF>1</CPF></item>",
                "atributo x",
            ),
            ("<item nItem=\"1\">z<CPF>1</CPF></item>", "não aceita texto"),
            (&item.repeat(2), "repete o valor '1'"),
            (&item.repeat(3), "não esperado"),
            (&format!("{item}<obs>12345</obs>"), "maior que o máximo"),
            (&format!("{item}<obs>1</obs>"), "menor que o mínimo"),
        ] {
            let erro = validar(corpo).unwrap_err();
            assert!(erro.contains(trecho), "{corpo}: {erro}");
        }
    }

    #[test]
    fn padrao_do_xsd_casa_o_texto_inteiro() {
        let regex = Regex::new(&converter_padrao("[!-ÿ]{1}[ -ÿ]*|a$|[[&~]")).unwrap();
        assert!(regex.is_match("é um"));
        assert!(!regex.is_match(" x"));
        assert!(!regex.is_match("a\nb"));
        assert!(regex.is_match("["));
    }

    #[test]
    fn carrega_todos_os_schemas() {
        let Ok(pasta) = std::env::var("RUSTNFE_SCHEMAS_DIR") else {
            return;
        };
        let mut erros = Vec::new();
        for item in fs::read_dir(pasta).unwrap().flatten() {
            let caminho = item.path();
            if caminho.extension().is_some_and(|ext| ext == "xsd")
                && let Err(erro) = Schema::carregar(&caminho)
            {
                erros.push(format!("{}: {erro}", nome_arquivo(&caminho)));
            }
        }
        // Arquivos oficiais incompletos: citam tipos ou inclusos que não acompanham o pacote.
        erros.retain(|erro| {
            ![
                "e211110_v1.00.xsd",
                "procComprovanteEntregaNFe_v1.00.xsd",
                "procEventoNFe_v99.99.xsd",
                "retComprovanteEntregaNFe_v1.00.xsd",
            ]
            .iter()
            .any(|arquivo| erro.starts_with(arquivo))
        });
        assert!(erros.is_empty(), "{}", erros.join("\n"));
    }

    /// Grava em `RUSTNFE_XSD_SAIDA` o resultado de cada par `schema|arquivo` listado em
    /// `RUSTNFE_XSD_CASOS`, para comparar com outro validador.
    #[test]
    fn compara_com_outro_validador() {
        let (Ok(casos), Ok(pasta), Ok(saida)) = (
            std::env::var("RUSTNFE_XSD_CASOS"),
            std::env::var("RUSTNFE_SCHEMAS_DIR"),
            std::env::var("RUSTNFE_XSD_SAIDA"),
        ) else {
            return;
        };
        let inicio = std::time::Instant::now();
        let mut linhas = String::new();
        for caso in fs::read_to_string(casos).unwrap().lines() {
            let (schema, arquivo) = caso.split_once('|').unwrap();
            let xml = fs::read_to_string(arquivo).unwrap();
            let resultado = match validar_xml(&xml, Path::new(&pasta), schema) {
                Ok(()) => "ok".to_string(),
                Err(erro) => erro,
            };
            if inicio.elapsed().as_secs() > 50 {
                break;
            }
            linhas.push_str(&format!("{caso}|{}\n", resultado.replace('\n', " ")));
        }
        fs::write(saida, linhas).unwrap();
    }
}
