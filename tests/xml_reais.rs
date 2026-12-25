// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

//! Lê notas reais e confere se o XML gerado de novo é igual ao original.
//!
//! As notas não acompanham o projeto. Informe a pasta delas na variável `RUSTNFE_XML_DIR`. Sem a
//! variável, o teste não verifica nada.

use std::{collections::BTreeMap, env, fs, path::Path, path::PathBuf};

use rust_nfe::RustNfe;
use rust_nfe::convnf::VersaoQrCodeNF;

fn arquivos(pasta: &Path, lista: &mut Vec<PathBuf>) {
    for item in fs::read_dir(pasta).unwrap().flatten() {
        let caminho = item.path();
        if caminho.is_dir() {
            arquivos(&caminho, lista);
        } else if caminho.extension().is_some_and(|ext| ext == "xml") {
            lista.push(caminho);
        }
    }
}

fn trecho<'a>(xml: &'a str, inicio: &str, fim: &str) -> &'a str {
    let Some(i) = xml.find(inicio) else { return "" };
    xml[i..].find(fim).map_or("", |f| &xml[i..i + f])
}

/// Primeira diferença entre os textos, com o nome da última tag aberta antes dela.
fn diferenca(a: &str, b: &str) -> String {
    let n = a
        .char_indices()
        .zip(b.chars())
        .find(|((_, x), y)| x != y)
        .map_or(a.len().min(b.len()), |((i, _), _)| i);
    let tag = a[..n].rfind('<').map_or("", |i| {
        a[i + 1..n].split(['>', ' ']).next().unwrap_or_default()
    });
    let corte = |t: &str| {
        t.get(n..)
            .unwrap_or("")
            .chars()
            .take(24)
            .collect::<String>()
    };
    format!(
        "depois de <{tag}>: original `{}` gerado `{}`",
        corte(a),
        corte(b)
    )
}

/// Notas antigas foram gravadas sem o zero à esquerda do CEP.
fn completar_cep(xml: &str) -> String {
    let mut partes = xml.split("<CEP>");
    let mut saida = partes.next().unwrap_or_default().to_string();
    for parte in partes {
        let (cep, resto) = parte.split_once('<').unwrap_or((parte, ""));
        saida.push_str(&format!("<CEP>{cep:0>8}<{resto}"));
    }
    saida
}

#[test]
fn notas_reais_vao_e_voltam() {
    let Ok(pasta) = env::var("RUSTNFE_XML_DIR") else {
        return;
    };
    let mut lista = Vec::new();
    arquivos(Path::new(&pasta), &mut lista);
    let (mut lidas, mut iguais, mut recusadas) = (0, 0, 0);
    let mut diferencas: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for caminho in lista {
        let Ok(xml) = fs::read_to_string(&caminho) else {
            continue;
        };
        let original = trecho(&xml, "<infNFe ", "</infNFe>");
        if original.is_empty() {
            continue;
        }
        lidas += 1;
        let mut nfe = RustNfe::new();
        assert!(
            nfe.nota_fiscal.load_from_string(&xml),
            "{}: {}",
            caminho.display(),
            nfe.nota_fiscal.erro()
        );
        nfe.config.set_versao_qr_code(VersaoQrCodeNF::V300);
        let gerou = nfe.nota_fiscal.gerar(&nfe.config);
        let nota = &nfe.nota_fiscal.nfe[0];
        if !gerou {
            // Notas antigas podem descumprir uma regra criada depois da emissão.
            eprintln!("recusada: {} ({})", nota.erro(), caminho.display());
            recusadas += 1;
            continue;
        }
        let original = completar_cep(original);
        let gerado = trecho(nota.xml_original(), "<infNFe ", "</infNFe>");
        if gerado == original {
            iguais += 1;
        } else {
            let texto = diferenca(&original, gerado);
            diferencas.entry(texto).or_default().push(caminho);
        }
    }
    eprintln!("{lidas} notas lidas, {iguais} iguais, {recusadas} recusadas");
    for (diferenca, caminhos) in &diferencas {
        eprintln!(
            "{:4} {diferenca} ({})",
            caminhos.len(),
            caminhos[0].display()
        );
    }
    assert!(lidas > 0, "nenhuma nota em {pasta}");
    assert!(diferencas.is_empty());
}
