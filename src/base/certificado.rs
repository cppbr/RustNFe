// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

//! Certificado digital A1 (PFX/PKCS#12).

use std::{fmt, fs};

use super::ber::pfx_para_der;
use base64::prelude::{BASE64_STANDARD, Engine};
use p12_keystore::{KeyStore, Pkcs12ImportPolicy};
use rsa::{PrivateKey, pkcs8::DecodePrivateKey};
use sha1::{Digest, Sha1};
use x509_cert::{Certificate, der::Decode};

struct Carregado {
    chave: PrivateKey,
    pkcs8: Vec<u8>,
    der: Vec<u8>,
    cadeia: Vec<Vec<u8>>,
    pfx: Vec<u8>,
    numero_serie: String,
    issuer: String,
    subject: String,
    emissao: String,
    vencimento: String,
}

/// Certificado digital do emitente. Informe o caminho e a senha e chame [`Self::carregar`].
#[derive(Default)]
pub struct Certificado {
    caminho: String,
    senha: String,
    caminhos_ac: Vec<String>,
    erro: String,
    carregado: Option<Carregado>,
}

/// A senha e a chave privada não aparecem na saída de depuração.
impl fmt::Debug for Certificado {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Certificado")
            .field("caminho", &self.caminho)
            .field("carregado", &self.carregado.is_some())
            .field("erro", &self.erro)
            .finish_non_exhaustive()
    }
}

impl Certificado {
    pub fn set_caminho(&mut self, caminho: impl Into<String>) {
        self.caminho = caminho.into();
    }

    pub fn set_senha(&mut self, senha: impl Into<String>) {
        self.senha = senha.into();
    }

    /// Certificado de uma autoridade certificadora, em PEM ou DER, aceito na conexão com a SEFAZ.
    pub fn add_caminho_ac(&mut self, caminho: impl Into<String>) {
        self.caminhos_ac.push(caminho.into());
    }

    pub fn clear_caminhos_ac(&mut self) {
        self.caminhos_ac.clear();
    }

    pub(crate) fn caminhos_ac(&self) -> &[String] {
        &self.caminhos_ac
    }

    /// Lê o arquivo PFX. Em caso de falha, o motivo fica em [`Self::erro`].
    pub fn carregar(&mut self) -> bool {
        self.erro.clear();
        self.carregado = None;
        match self.ler() {
            Ok(carregado) => {
                self.carregado = Some(carregado);
                true
            }
            Err(erro) => {
                self.erro = erro;
                false
            }
        }
    }

    pub fn descarregar(&mut self) {
        self.carregado = None;
    }

    pub fn carregado(&self) -> bool {
        self.carregado.is_some()
    }

    pub fn erro(&self) -> &str {
        if self.erro.is_empty() && self.carregado.is_none() {
            return "Certificado não carregado.";
        }
        &self.erro
    }

    fn ler(&self) -> Result<Carregado, String> {
        if self.caminho.is_empty() || self.senha.is_empty() {
            return Err("Informe o caminho e a senha do certificado.".into());
        }
        let pfx = fs::read(&self.caminho)
            .map_err(|erro| format!("Erro ao abrir o certificado: {erro}"))?;
        let abrir =
            |pfx: &[u8]| KeyStore::from_pkcs12(pfx, &self.senha, Pkcs12ImportPolicy::Relaxed);
        let repositorio = abrir(&pfx)
            .or_else(|erro| abrir(&pfx_para_der(&pfx).ok_or(erro)?))
            .map_err(|erro| format!("Erro ao ler o certificado. Verifique a senha: {erro}"))?;
        let (_, cadeia) = repositorio
            .private_key_chain()
            .ok_or("O arquivo não contém a chave privada do certificado.")?;
        let pkcs8 = cadeia.key().as_der().to_vec();
        let chave = PrivateKey::from_pkcs8_der(&pkcs8)
            .map_err(|erro| format!("A chave privada não é RSA ou é inválida: {erro}"))?;
        let mut certificados = cadeia.certs().iter().map(|cert| cert.as_der().to_vec());
        let der = certificados
            .next()
            .ok_or("O arquivo não contém o certificado da chave privada.")?;
        let x509 =
            Certificate::from_der(&der).map_err(|erro| format!("Certificado inválido: {erro}"))?;
        let dados = x509.tbs_certificate();
        Ok(Carregado {
            chave,
            pkcs8,
            numero_serie: dados
                .serial_number()
                .as_bytes()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect(),
            issuer: dados.issuer().to_string(),
            subject: dados.subject().to_string(),
            emissao: dados.validity().not_before.to_date_time().to_string(),
            vencimento: dados.validity().not_after.to_date_time().to_string(),
            cadeia: certificados.collect(),
            der,
            pfx,
        })
    }

    fn campo(&self, campo: impl Fn(&Carregado) -> &str) -> &str {
        self.carregado.as_ref().map_or("", campo)
    }

    /// Número de série em hexadecimal.
    pub fn numero_serie(&self) -> &str {
        self.campo(|c| &c.numero_serie)
    }

    pub fn issuer_name(&self) -> &str {
        self.campo(|c| &c.issuer)
    }

    pub fn subject_name(&self) -> &str {
        self.campo(|c| &c.subject)
    }

    /// Início da validade, em UTC.
    pub fn data_emissao(&self) -> Option<&str> {
        self.carregado.as_ref().map(|c| c.emissao.as_str())
    }

    /// Fim da validade, em UTC.
    pub fn data_vencimento(&self) -> Option<&str> {
        self.carregado.as_ref().map(|c| c.vencimento.as_str())
    }

    pub fn certificadora(&self) -> &str {
        nome_comum(self.issuer_name())
    }

    pub fn razao_social(&self) -> &str {
        let nome = nome_comum(self.subject_name());
        nome.rsplit_once(':').map_or(nome, |(razao, _)| razao)
    }

    /// CNPJ ou CPF do titular, presente no nome do certificado ICP-Brasil.
    pub fn cnpj(&self) -> &str {
        nome_comum(self.subject_name())
            .rsplit_once(':')
            .map_or("", |(_, documento)| documento)
    }

    /// Certificado em Base64, no formato da tag `X509Certificate`.
    pub fn base64(&self) -> String {
        self.carregado
            .as_ref()
            .map(|c| BASE64_STANDARD.encode(&c.der))
            .unwrap_or_default()
    }

    /// Assina com RSA e SHA-1, algoritmo exigido no leiaute da NF-e. Devolve em Base64.
    pub(crate) fn assinar_sha1(&self, dados: &[u8]) -> Result<String, String> {
        let carregado = self
            .carregado
            .as_ref()
            .ok_or("Carregue o certificado digital antes de assinar.")?;
        let resumo = Sha1::digest(dados);
        carregado
            .chave
            .pkcs1v15_sign_prehash::<Sha1>(&resumo)
            .map(|assinatura| BASE64_STANDARD.encode(assinatura))
            .map_err(|erro| format!("Erro ao assinar o documento: {erro}"))
    }

    /// Identidade apresentada na conexão com a SEFAZ.
    pub(crate) fn identidade_tls(&self) -> Result<native_tls::Identity, String> {
        let carregado = self
            .carregado
            .as_ref()
            .ok_or("Carregue o certificado digital antes de acessar a SEFAZ.")?;
        let erro = |erro| format!("Erro ao usar o certificado na conexão: {erro}");
        // O Windows abre o PFX diretamente. Nos demais, o OpenSSL 3 recusa os algoritmos antigos
        // ainda comuns no A1, por isso a chave e a cadeia já decifradas são entregues em PEM.
        if cfg!(windows) {
            return native_tls::Identity::from_pkcs12(&carregado.pfx, &self.senha).map_err(erro);
        }
        let mut cadeia = pem("CERTIFICATE", &carregado.der);
        for certificado in &carregado.cadeia {
            cadeia.push_str(&pem("CERTIFICATE", certificado));
        }
        let chave = pem("PRIVATE KEY", &carregado.pkcs8);
        native_tls::Identity::from_pkcs8(cadeia.as_bytes(), chave.as_bytes()).map_err(erro)
    }
}

fn pem(tipo: &str, der: &[u8]) -> String {
    let base64 = BASE64_STANDARD.encode(der);
    let mut saida = format!("-----BEGIN {tipo}-----\n");
    let mut resto = base64.as_str();
    while !resto.is_empty() {
        let (linha, proximo) = resto.split_at(resto.len().min(64));
        saida.push_str(linha);
        saida.push('\n');
        resto = proximo;
    }
    saida.push_str(&format!("-----END {tipo}-----\n"));
    saida
}

/// Valor do `CN` de um nome X.509.
fn nome_comum(nome: &str) -> &str {
    let Some(inicio) = nome.find("CN=") else {
        return "";
    };
    let valor = &nome[inicio + 3..];
    let fim = valor
        .char_indices()
        .find(|(i, c)| *c == ',' && !valor[..*i].ends_with('\\'))
        .map_or(valor.len(), |(i, _)| i);
    &valor[..fim]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nome_comum_do_titular() {
        let nome = "CN=EMPRESA FICTICIA LTDA:12345678000195,OU=AC TESTE,C=BR";
        assert_eq!(nome_comum(nome), "EMPRESA FICTICIA LTDA:12345678000195");
        assert_eq!(nome_comum("CN=A\\, B:1,C=BR"), "A\\, B:1");
        assert_eq!(nome_comum("C=BR"), "");
    }

    #[test]
    fn sem_certificado() {
        let mut certificado = Certificado::default();
        assert_eq!(certificado.erro(), "Certificado não carregado.");
        certificado.set_caminho("inexistente.pfx");
        certificado.set_senha("segredo");
        assert!(!certificado.carregar());
        assert!(certificado.erro().starts_with("Erro ao abrir"));
        assert!(certificado.assinar_sha1(b"x").is_err());
        assert!(!format!("{certificado:?}").contains("segredo"));
    }
}
