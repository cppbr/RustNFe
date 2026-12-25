// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

//! Escrita e leitura sequencial de XML.

use roxmltree::{Document, Node};

/// Escapa os caracteres reservados do XML.
pub fn escapar(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    for caractere in texto.chars() {
        match caractere {
            '<' => saida.push_str("&lt;"),
            '>' => saida.push_str("&gt;"),
            '&' => saida.push_str("&amp;"),
            '"' => saida.push_str("&quot;"),
            _ => saida.push(caractere),
        }
    }
    saida
}

/// Monta um XML sem espaços nem quebras de linha entre as tags.
#[derive(Debug, Default)]
pub struct XmlEscritor {
    xml: String,
    abertas: Vec<String>,
    pendente: bool,
}

impl XmlEscritor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn abrir(&mut self, nome: &str) {
        self.concluir_abertura();
        self.xml.push('<');
        self.xml.push_str(nome);
        self.abertas.push(nome.to_string());
        self.pendente = true;
    }

    /// Atributo da última tag aberta.
    pub fn atributo(&mut self, nome: &str, valor: &str) {
        debug_assert!(self.pendente, "atributo fora da abertura de uma tag");
        self.xml.push_str(&format!(
            " {nome}=\"{}\"",
            escapar(valor)
                .replace('\n', "&#10;")
                .replace('\r', "&#13;")
                .replace('\t', "&#9;")
        ));
    }

    /// Fecha a última tag aberta. Sem conteúdo, resulta em `<tag/>`.
    pub fn fechar(&mut self) {
        let Some(nome) = self.abertas.pop() else {
            return;
        };
        if self.pendente {
            self.xml.push_str("/>");
            self.pendente = false;
        } else {
            self.xml.push_str(&format!("</{nome}>"));
        }
    }

    /// Tag com o texto informado. O texto vazio resulta em `<tag></tag>`.
    pub fn texto(&mut self, nome: &str, valor: &str) {
        self.concluir_abertura();
        self.xml
            .push_str(&format!("<{nome}>{}</{nome}>", escapar(valor)));
    }

    /// Acrescenta um trecho de XML já pronto.
    pub fn trecho(&mut self, xml: &str) {
        self.concluir_abertura();
        self.xml.push_str(xml);
    }

    /// Fecha as tags pendentes e devolve o XML.
    pub fn concluir(mut self) -> String {
        while !self.abertas.is_empty() {
            self.fechar();
        }
        self.xml
    }

    fn concluir_abertura(&mut self) {
        if self.pendente {
            self.xml.push('>');
            self.pendente = false;
        }
    }
}

#[derive(Debug)]
enum Evento {
    Inicio {
        nome: String,
        namespace: String,
        atributos: Vec<(String, String)>,
    },
    Fim(String),
    Texto(String),
}

/// Percorre um XML elemento a elemento. O documento é verificado por inteiro na criação, então a
/// leitura nunca encontra um XML truncado ou malformado.
#[derive(Debug)]
pub struct XmlLeitor {
    eventos: Vec<Evento>,
    posicao: usize,
}

impl XmlLeitor {
    pub fn new(xml: &str) -> Result<Self, String> {
        let xml = xml.trim_start_matches('\u{feff}').trim_start();
        let documento = Document::parse(xml).map_err(|erro| format!("XML inválido: {erro}"))?;
        let mut eventos = Vec::new();
        percorrer(documento.root(), &mut eventos);
        Ok(Self {
            eventos,
            posicao: 0,
        })
    }

    fn atual(&self) -> Option<&Evento> {
        self.eventos.get(self.posicao)
    }

    /// Nome da tag atual, sem prefixo. Vazio quando a posição atual é um texto.
    pub fn nome(&self) -> &str {
        match self.atual() {
            Some(Evento::Inicio { nome, .. } | Evento::Fim(nome)) => nome,
            _ => "",
        }
    }

    pub fn namespace(&self) -> &str {
        match self.atual() {
            Some(Evento::Inicio { namespace, .. }) => namespace,
            _ => "",
        }
    }

    pub fn inicio(&self) -> bool {
        matches!(self.atual(), Some(Evento::Inicio { .. }))
    }

    pub fn fim(&self) -> bool {
        matches!(self.atual(), Some(Evento::Fim(_)))
    }

    pub fn acabou(&self) -> bool {
        self.posicao >= self.eventos.len()
    }

    pub fn avancar(&mut self) {
        self.posicao += 1;
    }

    /// A posição atual é o fechamento da tag informada ou o fim do documento.
    pub fn terminou(&self, nome: &str) -> bool {
        self.acabou() || (self.fim() && self.nome() == nome)
    }

    pub fn tem_atributo(&self, nome: &str) -> bool {
        self.buscar_atributo(nome).is_some()
    }

    /// Valor do atributo da tag atual. Vazio quando não existe.
    pub fn atributo(&self, nome: &str) -> String {
        self.buscar_atributo(nome).unwrap_or_default().to_string()
    }

    fn buscar_atributo(&self, nome: &str) -> Option<&str> {
        match self.atual() {
            Some(Evento::Inicio { atributos, .. }) => atributos
                .iter()
                .find(|(atributo, _)| atributo == nome)
                .map(|(_, valor)| valor.as_str()),
            _ => None,
        }
    }

    /// Avança até a próxima tag filha. Devolve `false` ao chegar no fechamento da tag atual.
    pub fn proximo_inicio(&mut self) -> bool {
        loop {
            self.avancar();
            match self.atual() {
                Some(Evento::Inicio { .. }) => return true,
                Some(Evento::Texto(_)) => {}
                Some(Evento::Fim(_)) | None => return false,
            }
        }
    }

    /// Lê o texto da tag atual e para no fechamento dela.
    pub fn ler_texto(&mut self) -> String {
        let mut texto = String::new();
        if !self.inicio() {
            return texto;
        }
        let mut nivel = 0;
        loop {
            self.avancar();
            match self.atual() {
                Some(Evento::Texto(trecho)) => texto.push_str(trecho),
                Some(Evento::Inicio { .. }) => nivel += 1,
                Some(Evento::Fim(_)) if nivel > 0 => nivel -= 1,
                Some(Evento::Fim(_)) | None => return texto,
            }
        }
    }

    /// Lê o texto da tag atual. Devolve `None` quando ele está vazio.
    pub fn valor(&mut self) -> Option<String> {
        Some(self.ler_texto()).filter(|texto| !texto.is_empty())
    }

    /// Vai até o fechamento da tag atual, ignorando o conteúdo.
    pub fn pular(&mut self) {
        self.ler_texto();
    }
}

fn percorrer(no: Node, eventos: &mut Vec<Evento>) {
    for filho in no.children() {
        if filho.is_text() {
            eventos.push(Evento::Texto(filho.text().unwrap_or_default().to_string()));
        } else if filho.is_element() {
            let nome = filho.tag_name().name().to_string();
            eventos.push(Evento::Inicio {
                nome: nome.clone(),
                namespace: filho.tag_name().namespace().unwrap_or_default().to_string(),
                atributos: filho
                    .attributes()
                    .map(|atributo| (atributo.name().to_string(), atributo.value().to_string()))
                    .collect(),
            });
            percorrer(filho, eventos);
            eventos.push(Evento::Fim(nome));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escreve_como_a_cppnfe() {
        let mut xml = XmlEscritor::new();
        xml.abrir("a");
        xml.atributo("x", "1&\"2\"");
        xml.texto("b", "A & B <c>");
        xml.texto("vazio", "");
        xml.abrir("grupo");
        xml.fechar();
        assert_eq!(
            xml.concluir(),
            "<a x=\"1&amp;&quot;2&quot;\"><b>A &amp; B &lt;c&gt;</b><vazio></vazio><grupo/></a>"
        );
    }

    #[test]
    fn le_na_ordem_do_documento() {
        let mut xml = XmlLeitor::new(
            "<?xml version=\"1.0\"?><n:a xmlns:n=\"u\" i=\"7\"> <b>1 &lt; 2</b><c><d/></c></n:a>",
        )
        .unwrap();
        assert_eq!((xml.nome(), xml.namespace()), ("a", "u"));
        assert_eq!(xml.atributo("i"), "7");
        assert!(xml.proximo_inicio());
        assert_eq!(xml.valor().as_deref(), Some("1 < 2"));
        assert!(xml.proximo_inicio());
        xml.pular();
        assert_eq!(xml.nome(), "c");
        assert!(!xml.proximo_inicio());
        assert!(xml.terminou("a"));
    }

    #[test]
    fn recusa_xml_truncado() {
        assert!(XmlLeitor::new("<a><b>1</b>").is_err());
        assert!(XmlLeitor::new("").is_err());
    }
}
