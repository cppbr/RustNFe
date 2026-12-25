// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

//! Configurações comuns aos documentos fiscais eletrônicos.

use crate::base::convdf::{TpAmb, UF};

macro_rules! campos {
    ($tipo:ident { $($(#[$doc:meta])* $campo:ident, $set:ident: $valor:ty;)* }) => {
        impl $tipo {
            $(
                $(#[$doc])*
                pub fn $campo(&self) -> $valor {
                    self.$campo
                }

                pub fn $set(&mut self, valor: $valor) {
                    self.$campo = valor;
                }
            )*
        }
    };
}

macro_rules! textos {
    ($tipo:ident { $($(#[$doc:meta])* $campo:ident, $set:ident;)* }) => {
        impl $tipo {
            $(
                $(#[$doc])*
                pub fn $campo(&self) -> &str {
                    &self.$campo
                }

                pub fn $set(&mut self, valor: impl Into<String>) {
                    self.$campo = valor.into();
                }
            )*
        }
    };
}

pub(crate) use {campos, textos};

/// Pastas dos arquivos gerados e dos schemas XSD.
#[derive(Debug, Clone, Default)]
pub struct ConfArquivos {
    caminho_salvar: String,
    caminho_schema: String,
    caminho_salvar_evento: String,
    caminho_salvar_consulta: String,
    salvar: bool,
    salvar_logs: bool,
    salvar_por_ano_mes_dia: bool,
    salvar_por_ano_mes: bool,
    salvar_por_ano: bool,
    salvar_por_mes: bool,
    salvar_por_dia: bool,
    salvar_por_cnpj: bool,
    salvar_por_modelo: bool,
}

textos!(ConfArquivos {
    /// Pasta base dos arquivos salvos. Vazia, vale a pasta atual do processo.
    caminho_salvar, set_caminho_salvar;
    /// Pasta com os arquivos XSD da NF-e.
    caminho_schema, set_caminho_schema;
    caminho_salvar_evento, set_caminho_salvar_evento;
    caminho_salvar_consulta, set_caminho_salvar_consulta;
});

campos!(ConfArquivos {
    /// Salva os XML gerados e autorizados.
    salvar, set_salvar: bool;
    /// Salva o que é enviado e recebido dos serviços web.
    salvar_logs, set_salvar_logs: bool;
    salvar_por_ano_mes_dia, set_salvar_por_ano_mes_dia: bool;
    salvar_por_ano_mes, set_salvar_por_ano_mes: bool;
    salvar_por_ano, set_salvar_por_ano: bool;
    salvar_por_mes, set_salvar_por_mes: bool;
    salvar_por_dia, set_salvar_por_dia: bool;
    salvar_por_cnpj, set_salvar_por_cnpj: bool;
    salvar_por_modelo, set_salvar_por_modelo: bool;
});

/// Protocolos aceitos na conexão com a SEFAZ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProtocoloTls {
    /// TLS 1.2 ou superior.
    #[default]
    Seguros,
    /// Somente TLS 1.2, para servidores que falham na negociação do TLS 1.3.
    Tls12,
    /// TLS 1.0 ou superior.
    Tls10OuSuperior,
}

/// Acesso aos serviços web.
#[derive(Debug, Clone)]
pub struct ConfWebServices {
    uf: UF,
    tpamb: TpAmb,
    timeout_conexao: u32,
    timeout_assincrono: u32,
    tentativas: u32,
    protocolo_tls: ProtocoloTls,
    proxy_host: String,
    proxy_port: u16,
    proxy_user: String,
    proxy_password: Segredo,
    compactar: bool,
    compactar_acima_de: usize,
    verificar_tls: bool,
}

/// Texto que não aparece na saída de depuração.
#[derive(Clone, Default)]
struct Segredo(String);

impl std::fmt::Debug for Segredo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("***")
    }
}

impl Default for ConfWebServices {
    fn default() -> Self {
        Self {
            uf: UF::None,
            tpamb: TpAmb::None,
            timeout_conexao: 0,
            timeout_assincrono: 0,
            tentativas: 0,
            protocolo_tls: ProtocoloTls::default(),
            proxy_host: String::new(),
            proxy_port: 0,
            proxy_user: String::new(),
            proxy_password: Segredo::default(),
            compactar: false,
            compactar_acima_de: 0,
            verificar_tls: true,
        }
    }
}

campos!(ConfWebServices {
    uf, set_uf: UF;
    tpamb, set_tpamb: TpAmb;
    /// Tempo limite da conexão, em milissegundos. Zero usa o padrão da biblioteca.
    timeout_conexao, set_timeout_conexao: u32;
    /// Espera entre as consultas do recibo no envio assíncrono, em milissegundos.
    timeout_assincrono, set_timeout_assincrono: u32;
    /// Quantidade de consultas do recibo no envio assíncrono.
    tentativas, set_tentativas: u32;
    protocolo_tls, set_protocolo_tls: ProtocoloTls;
    proxy_port, set_proxy_port: u16;
    /// Compacta o lote de notas com GZip.
    compactar, set_compactar: bool;
    /// Tamanho em KB a partir do qual o lote é compactado.
    compactar_acima_de, set_compactar_acima_de: usize;
    /// Verifica o certificado do servidor. Só desligue para diagnóstico.
    verificar_tls, set_verificar_tls: bool;
});

textos!(ConfWebServices {
    proxy_host, set_proxy_host;
    proxy_user, set_proxy_user;
});

impl ConfWebServices {
    pub(crate) fn proxy_password(&self) -> &str {
        &self.proxy_password.0
    }

    pub fn set_proxy_password(&mut self, senha: impl Into<String>) {
        self.proxy_password = Segredo(senha.into());
    }
}
