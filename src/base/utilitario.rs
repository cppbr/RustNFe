// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

//! Funções de apoio a números, datas, textos e arquivos.

use std::{fs, io, path::Path};

use chrono::{DateTime, Datelike, Local, NaiveDate, NaiveDateTime, SecondsFormat, TimeZone};

/// Formatos de saída de data e hora.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatoData {
    /// `aaaa-mm-dd`
    Data,
    /// ISO 8601 com o fuso horário.
    Iso,
}

/// Zero dentro da tolerância de ponto flutuante usada na CppNFe (`qFuzzyIsNull`).
pub fn quase_zero(valor: f64) -> bool {
    valor.abs() <= 0.000_000_000_001
}

/// Número decimal com a quantidade de casas informada.
pub fn decimal(valor: f64, casas: usize) -> String {
    format!("{valor:.casas$}")
}

/// Converte para inteiro, devolvendo zero quando o texto não é numérico.
pub fn para_int(texto: &str) -> i32 {
    texto.trim().parse().unwrap_or(0)
}

/// Converte para decimal, devolvendo zero quando o texto não é numérico.
pub fn para_f64(texto: &str) -> f64 {
    texto.trim().parse().unwrap_or(0.0)
}

pub fn zeros_a_esquerda(texto: &str, tamanho: usize) -> String {
    format!("{texto:0>tamanho$}")
}

fn byte(texto: &str, caractere: usize) -> usize {
    texto
        .char_indices()
        .nth(caractere)
        .map_or(texto.len(), |(posicao, _)| posicao)
}

/// Trecho a partir de `inicio`, contado em caracteres. `tamanho` negativo vai até o fim.
pub fn mid(texto: &str, inicio: usize, tamanho: i32) -> &str {
    let resto = &texto[byte(texto, inicio)..];
    usize::try_from(tamanho).map_or(resto, |tamanho| left(resto, tamanho))
}

pub fn left(texto: &str, tamanho: usize) -> &str {
    &texto[..byte(texto, tamanho)]
}

pub fn right(texto: &str, tamanho: usize) -> &str {
    let total = texto.chars().count();
    &texto[byte(texto, total.saturating_sub(tamanho))..]
}

/// Trecho entre `inicio` e `fim`, incluindo os dois. Vazio quando algum não existe.
pub fn extrair(texto: &str, inicio: &str, fim: &str) -> String {
    let Some(comeco) = texto.find(inicio) else {
        return String::new();
    };
    let resto = &texto[comeco..];
    if fim.is_empty() {
        return resto.to_string();
    }
    resto
        .find(fim)
        .map(|posicao| resto[..posicao + fim.len()].to_string())
        .unwrap_or_default()
}

/// A chave de acesso tem 44 posições, com letras permitidas apenas no CNPJ.
pub fn formato_de_chave(chave: &str) -> bool {
    chave.len() == 44
        && chave.bytes().enumerate().all(|(posicao, byte)| {
            byte.is_ascii_digit() || ((6..18).contains(&posicao) && byte.is_ascii_uppercase())
        })
}

/// A chave de acesso tem o formato e o dígito verificador corretos.
pub fn chave_valida(chave: &str) -> bool {
    formato_de_chave(chave) && dv_modulo11(&chave[..43]) == para_int(&chave[43..])
}

/// Dígito verificador por módulo 11. Letras maiúsculas valem o código ASCII menos 48.
pub fn dv_modulo11(texto: &str) -> i32 {
    let mut soma = 0;
    let mut peso = 2;
    for caractere in texto.bytes().rev() {
        let valor = match caractere {
            b'0'..=b'9' | b'A'..=b'Z' => i32::from(caractere - b'0'),
            _ => 0,
        };
        soma += valor * peso;
        peso = if peso == 9 { 2 } else { peso + 1 };
    }
    let dv = 11 - soma % 11;
    if dv >= 10 { 0 } else { dv }
}

pub fn cpf_valido(cpf: &str) -> bool {
    let digitos: Vec<i32> = cpf
        .chars()
        .filter_map(|c| c.to_digit(10).map(|d| d as i32))
        .collect();
    if cpf.len() != 11 || digitos.len() != 11 || digitos.iter().all(|d| *d == digitos[0]) {
        return false;
    }
    (9..=10).all(|posicao| {
        let soma: i32 = (0..posicao)
            .map(|i| digitos[i] * (posicao as i32 + 1 - i as i32))
            .sum();
        let resto = soma % 11;
        digitos[posicao] == if resto < 2 { 0 } else { 11 - resto }
    })
}

fn interpretar(texto: &str) -> Option<DateTime<chrono::FixedOffset>> {
    if let Ok(data) = DateTime::parse_from_rfc3339(texto) {
        return Some(data);
    }
    let local = texto
        .parse::<NaiveDateTime>()
        .ok()
        .or_else(|| texto.parse::<NaiveDate>().ok()?.and_hms_opt(0, 0, 0))
        .or_else(|| {
            format!("{texto}-01")
                .parse::<NaiveDate>()
                .ok()?
                .and_hms_opt(0, 0, 0)
        })?;
    Local
        .from_local_datetime(&local)
        .earliest()
        .map(|data| data.fixed_offset())
}

/// Aceita data, data e hora ou competência (`aaaa-mm`). Devolve `None` se for inválida.
pub fn ler_data(texto: &str) -> Option<String> {
    let texto = texto.trim();
    interpretar(texto).map(|_| texto.to_string())
}

/// Instante correspondente à data, para comparações.
pub fn instante(data: Option<&str>) -> Option<DateTime<chrono::FixedOffset>> {
    interpretar(data?.trim())
}

/// Data e hora atuais, com o fuso horário local.
pub fn agora() -> String {
    Local::now().to_rfc3339_opts(SecondsFormat::Secs, false)
}

pub fn data_para_str(data: Option<&str>, formato: FormatoData) -> String {
    let Some(data) = data.map(str::trim) else {
        return String::new();
    };
    match formato {
        FormatoData::Data => left(data, 10).to_string(),
        // O fuso informado é preservado; sem fuso, vale o local.
        FormatoData::Iso if DateTime::parse_from_rfc3339(data).is_ok() => data.to_string(),
        FormatoData::Iso => interpretar(data)
            .map(|data| data.to_rfc3339_opts(SecondsFormat::Secs, false))
            .unwrap_or_default(),
    }
}

/// Aceita os formatos usados no leiaute: `yy`, `yyyy`, `MM`, `dd`, `hh`, `mm` e `ss`.
pub fn formatar_data(data: Option<&str>, formato: &str) -> String {
    let Some(data) = instante(data) else {
        return String::new();
    };
    let formato = formato
        .replace("yyyy", "%Y")
        .replace("yy", "%y")
        .replace("MM", "%m")
        .replace("dd", "%d")
        .replace("hh", "%H")
        .replace("mm", "%M")
        .replace("ss", "%S");
    data.format(&formato).to_string()
}

/// Ano da data, no fuso em que ela foi informada.
pub fn ano(data: Option<&str>) -> Option<i32> {
    instante(data).map(|data| data.year())
}

/// Grava em `pasta`, criando-a se preciso. Acrescenta `extensao` quando faltar.
pub fn salvar_arquivo(
    pasta: impl AsRef<Path>,
    nome: &str,
    extensao: &str,
    dados: &[u8],
) -> io::Result<()> {
    let pasta = pasta.as_ref();
    fs::create_dir_all(pasta)?;
    let nome = if nome.ends_with(extensao) {
        nome.to_string()
    } else {
        format!("{nome}{extensao}")
    };
    fs::write(pasta.join(nome), dados)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digito_verificador_aceita_cnpj_alfanumerico() {
        // A = 17 e B = 18; resultados 10 e 11 viram zero
        assert_eq!(dv_modulo11("A"), 0);
        assert_eq!(dv_modulo11("B"), 8);
    }

    #[test]
    fn chave_de_acesso() {
        let mut chave = String::from("1126121234567800019555001000000001100000001");
        chave += &dv_modulo11(&chave).to_string();
        assert!(chave_valida(&chave));
        assert!(!chave_valida(&chave[..43]));
        let letra = format!("1126A{}", &chave[5..]);
        assert!(!formato_de_chave(&letra));
        assert!(formato_de_chave(&chave.replacen("12345678", "12ABC678", 1)));
        assert!(!formato_de_chave(&chave.replacen('1', "á", 1)));
    }

    #[test]
    fn cpf() {
        assert!(cpf_valido("52998224725"));
        assert!(!cpf_valido("52998224724"));
        assert!(!cpf_valido("11111111111"));
        assert!(!cpf_valido("123"));
    }

    #[test]
    fn datas_preservam_o_fuso() {
        let texto = "2026-12-24T10:20:30-04:00";
        let data = Some(texto);
        assert_eq!(data_para_str(data, FormatoData::Iso), texto);
        assert_eq!(formatar_data(data, "yyMM"), "2612");
        assert_eq!(formatar_data(data, "dd"), "24");
        assert_eq!(ler_data("2026-13-01"), None);
        assert_eq!(ler_data("2026-12").as_deref(), Some("2026-12"));
        assert!(data_para_str(Some("2026-12-24T10:20:30"), FormatoData::Iso).len() > 19);
    }

    #[test]
    fn trechos_contam_caracteres() {
        assert_eq!(mid("ação fiscal", 1, 3), "ção");
        assert_eq!(mid("abc", 5, -1), "");
        assert_eq!(right("ação", 2), "ão");
        assert_eq!(extrair("x<a>1</a>y", "<a>", "</a>"), "<a>1</a>");
        assert_eq!(extrair("x", "<a>", "</a>"), "");
    }
}
