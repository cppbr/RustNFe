// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

//! Assinatura XML-DSig dos documentos fiscais, com RSA-SHA1 e C14N inclusiva.

use base64::{Engine, engine::general_purpose::STANDARD};
use roxmltree::{Document, Node};
use sha1::{Digest, Sha1};

use super::certificado::Certificado;

pub(crate) const NAMESPACE_XMLDSIG: &str = "http://www.w3.org/2000/09/xmldsig#";
const C14N: &str = "http://www.w3.org/TR/2001/REC-xml-c14n-20010315";

/// Canoniza o elemento e o que há dentro dele (C14N 1.0 inclusiva, sem comentários).
pub(crate) fn canonizar(no: Node) -> String {
    let mut saida = String::new();
    canonizar_elemento(no, true, &mut saida);
    saida
}

fn canonizar_elemento(no: Node, raiz: bool, saida: &mut String) {
    let nome = nome_qualificado(no);
    saida.push('<');
    saida.push_str(nome);

    // A raiz declara todos os namespaces em vigor. Os demais, só o que muda em relação ao pai.
    let mut namespaces: Vec<(&str, &str)> = no
        .namespaces()
        .map(|ns| (ns.name().unwrap_or_default(), ns.uri()))
        .filter(|(prefixo, _)| *prefixo != "xml")
        .collect();
    if raiz {
        namespaces.retain(|(prefixo, uri)| !(prefixo.is_empty() && uri.is_empty()));
    } else if let Some(pai) = no.parent_element() {
        namespaces.retain(|(prefixo, uri)| {
            let prefixo = (!prefixo.is_empty()).then_some(*prefixo);
            pai.lookup_namespace_uri(prefixo).unwrap_or_default() != *uri
        });
    }
    namespaces.sort_unstable();
    for (prefixo, uri) in namespaces {
        saida.push_str(" xmlns");
        if !prefixo.is_empty() {
            saida.push(':');
            saida.push_str(prefixo);
        }
        saida.push_str("=\"");
        escapar_atributo(uri, saida);
        saida.push('"');
    }

    let xml = no.document().input_text();
    let mut atributos: Vec<_> = no.attributes().collect();
    atributos.sort_unstable_by_key(|atributo| {
        (atributo.namespace().unwrap_or_default(), atributo.name())
    });
    for atributo in atributos {
        saida.push(' ');
        saida.push_str(&xml[atributo.range_qname()]);
        saida.push_str("=\"");
        escapar_atributo(atributo.value(), saida);
        saida.push('"');
    }
    saida.push('>');

    for filho in no.children() {
        if filho.is_element() {
            canonizar_elemento(filho, false, saida);
        } else if filho.is_text() {
            escapar_texto(filho.text().unwrap_or_default(), saida);
        }
    }
    saida.push_str("</");
    saida.push_str(nome);
    saida.push('>');
}

/// Nome como está escrito no documento, com o prefixo.
fn nome_qualificado<'a>(no: Node<'a, '_>) -> &'a str {
    let abertura = &no.document().input_text()[no.range()][1..];
    let fim = abertura
        .find(|c: char| c.is_ascii_whitespace() || matches!(c, '>' | '/'))
        .unwrap_or(abertura.len());
    &abertura[..fim]
}

fn escapar_texto(texto: &str, saida: &mut String) {
    for c in texto.chars() {
        match c {
            '&' => saida.push_str("&amp;"),
            '<' => saida.push_str("&lt;"),
            '>' => saida.push_str("&gt;"),
            '\r' => saida.push_str("&#xD;"),
            _ => saida.push(c),
        }
    }
}

fn escapar_atributo(texto: &str, saida: &mut String) {
    for c in texto.chars() {
        match c {
            '&' => saida.push_str("&amp;"),
            '<' => saida.push_str("&lt;"),
            '"' => saida.push_str("&quot;"),
            '\t' => saida.push_str("&#x9;"),
            '\n' => saida.push_str("&#xA;"),
            '\r' => saida.push_str("&#xD;"),
            _ => saida.push(c),
        }
    }
}

/// Assina o elemento `no` e inclui a `Signature` no fim da raiz do documento.
///
/// `id` é o valor do atributo `Id` do elemento assinado.
pub(crate) fn assinar_xml(
    xml: &str,
    no: &str,
    id: &str,
    certificado: &Certificado,
) -> Result<String, String> {
    // A roxmltree recusa DOCTYPE, o que evita incluir conteúdo externo no documento assinado.
    let documento = Document::parse(xml).map_err(|erro| format!("XML inválido: {erro}"))?;
    let alvo = documento
        .descendants()
        .find(|item| item.is_element() && item.tag_name().name() == no)
        .ok_or_else(|| format!("O XML não contém o elemento {no}."))?;
    if alvo.attribute("Id") != Some(id) {
        return Err(format!("O Id do elemento {no} não corresponde a {id}."));
    }

    let digest = STANDARD.encode(Sha1::digest(canonizar(alvo)));
    let signed_info = format!(
        "<SignedInfo>\
         <CanonicalizationMethod Algorithm=\"{C14N}\"/>\
         <SignatureMethod Algorithm=\"{NAMESPACE_XMLDSIG}rsa-sha1\"/>\
         <Reference URI=\"#{id}\">\
         <Transforms>\
         <Transform Algorithm=\"{NAMESPACE_XMLDSIG}enveloped-signature\"/>\
         <Transform Algorithm=\"{C14N}\"/>\
         </Transforms>\
         <DigestMethod Algorithm=\"{NAMESPACE_XMLDSIG}sha1\"/>\
         <DigestValue>{digest}</DigestValue>\
         </Reference>\
         </SignedInfo>"
    );
    let assinatura = |valor: &str, x509: &str| {
        format!(
            "<Signature xmlns=\"{NAMESPACE_XMLDSIG}\">{signed_info}\
             <SignatureValue>{valor}</SignatureValue>\
             <KeyInfo><X509Data><X509Certificate>{x509}</X509Certificate></X509Data></KeyInfo>\
             </Signature>"
        )
    };

    let previa = assinatura("", "");
    let previa = Document::parse(&previa).map_err(|erro| erro.to_string())?;
    let canonico = previa
        .root_element()
        .first_element_child()
        .map(canonizar)
        .unwrap_or_default();
    let valor = certificado.assinar_sha1(canonico.as_bytes())?;

    inserir_no_fim(xml, &documento, &assinatura(&valor, &certificado.base64()))
}

/// Inclui o trecho como último filho da raiz.
fn inserir_no_fim(xml: &str, documento: &Document, trecho: &str) -> Result<String, String> {
    let raiz = documento.root_element().range();
    let fechamento = xml[raiz.clone()]
        .rfind("</")
        .ok_or("O XML não tem conteúdo.")?;
    let posicao = raiz.start + fechamento;
    Ok(format!("{}{trecho}{}", &xml[..posicao], &xml[posicao..]))
}

/// Remove da raiz os filhos com os nomes informados, como uma assinatura anterior.
pub(crate) fn remover_filhos(xml: &str, nomes: &[&str]) -> Result<String, String> {
    let documento = Document::parse(xml).map_err(|erro| format!("XML inválido: {erro}"))?;
    let mut saida = xml.to_string();
    let mut trechos: Vec<_> = documento
        .root_element()
        .children()
        .filter(|no| no.is_element() && nomes.contains(&no.tag_name().name()))
        .map(|no| no.range())
        .collect();
    trechos.reverse();
    for trecho in trechos {
        saida.replace_range(trecho, "");
    }
    Ok(saida)
}

/// Confere o resumo de cada elemento assinado. Não confere a cadeia do certificado.
#[cfg(test)]
pub(crate) fn conferir_digest(xml: &str) -> Result<usize, String> {
    let documento = Document::parse(xml).map_err(|erro| format!("XML inválido: {erro}"))?;
    let mut total = 0;
    for referencia in documento
        .descendants()
        .filter(|no| no.has_tag_name((NAMESPACE_XMLDSIG, "Reference")))
    {
        let id = referencia
            .attribute("URI")
            .and_then(|uri| uri.strip_prefix('#'))
            .unwrap_or_default();
        let esperado = referencia
            .children()
            .find(|no| no.has_tag_name((NAMESPACE_XMLDSIG, "DigestValue")))
            .and_then(|no| no.text())
            .unwrap_or_default();
        let assinado = documento
            .descendants()
            .find(|no| no.attribute("Id") == Some(id))
            .ok_or_else(|| format!("O elemento assinado {id} não está no XML."))?;
        let calculado = STANDARD.encode(Sha1::digest(canonizar(assinado)));
        if calculado != esperado.trim() {
            return Err(format!("O conteúdo de {id} difere do que foi assinado."));
        }
        total += 1;
    }
    Ok(total)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn canoniza_atributos_namespaces_e_escapes() {
        let xml = "<a xmlns=\"urn:a\" xmlns:z=\"urn:z\"><!-- x --><b z:c='2' b=\"1&quot;&#10;\" a='&lt;>'>\
                   <c/>&amp;&gt;<![CDATA[<x>]]></b></a>";
        let documento = Document::parse(xml).unwrap();
        let b = documento.root_element().first_element_child().unwrap();
        assert_eq!(
            canonizar(b),
            "<b xmlns=\"urn:a\" xmlns:z=\"urn:z\" a=\"&lt;>\" b=\"1&quot;&#xA;\" z:c=\"2\">\
             <c></c>&amp;&gt;&lt;x&gt;</b>"
        );
    }

    #[test]
    fn remove_assinatura_anterior() {
        let xml = "<NFe><infNFe>1</infNFe><Signature>x</Signature></NFe>";
        assert_eq!(
            remover_filhos(xml, &["Signature"]).unwrap(),
            "<NFe><infNFe>1</infNFe></NFe>"
        );
    }

    #[test]
    fn certificado_ausente_nao_assina() {
        let xml = "<NFe><infNFe Id=\"NFe1\">1</infNFe></NFe>";
        assert!(assinar_xml(xml, "infNFe", "NFe1", &Certificado::default()).is_err());
        assert!(assinar_xml(xml, "infNFe", "NFe2", &Certificado::default()).is_err());
    }

    /// Notas reais, fora do projeto. Veja `tests/xml_reais.rs`.
    #[test]
    fn digest_das_notas_reais() {
        let Ok(pasta) = std::env::var("RUSTNFE_XML_DIR") else {
            return;
        };
        let mut pastas = vec![std::path::PathBuf::from(pasta)];
        let (mut assinaturas, mut erros) = (0, Vec::new());
        while let Some(pasta) = pastas.pop() {
            for item in std::fs::read_dir(pasta).unwrap().flatten() {
                let caminho = item.path();
                if caminho.is_dir() {
                    pastas.push(caminho);
                } else if let Ok(xml) = std::fs::read_to_string(&caminho) {
                    // Dentro do envelope SOAP, a C14N inclusiva herda os namespaces dele.
                    if !xml.contains("<DigestValue>") || xml.contains("Envelope") {
                        continue;
                    }
                    match conferir_digest(&xml) {
                        Ok(total) => assinaturas += total,
                        Err(erro) => erros.push(format!("{}: {erro}", caminho.display())),
                    }
                }
            }
        }
        eprintln!("{assinaturas} assinaturas conferidas");
        assert!(erros.is_empty(), "{}", erros.join("\n"));
    }
}
