// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use chrono::{Datelike, Local};

use super::TabelaClassTrib;
use crate::base::certificado::Certificado;
use crate::base::config::{ConfArquivos, ConfWebServices, campos, textos};
use crate::base::convdf::{ModeloDF, modelo_df_to_str};
use crate::convnf::{IndSinc, TpEmis, VersaoNF, VersaoQrCodeNF};

/// Configurações da NF-e e da NFC-e.
#[derive(Debug)]
pub struct ConfigNFe {
    pub certificado: Certificado,
    pub arquivos: ConfArquivos,
    pub webservices: ConfWebServices,
    /// Opcional. Valida os grupos do IBSCBS ao gerar a nota.
    pub tabela_class_trib: TabelaClassTrib,
    modelo: ModeloDF,
    versao: VersaoNF,
    id_csc: String,
    csc: String,
    versao_qr_code: VersaoQrCodeNF,
    indicador_sincrono: IndSinc,
    tipo_emissao: TpEmis,
}

impl Default for ConfigNFe {
    fn default() -> Self {
        Self {
            certificado: Certificado::default(),
            arquivos: ConfArquivos::default(),
            webservices: ConfWebServices::default(),
            tabela_class_trib: TabelaClassTrib::default(),
            modelo: ModeloDF::NFe,
            versao: VersaoNF::V400,
            id_csc: String::new(),
            csc: String::new(),
            versao_qr_code: VersaoQrCodeNF::V200,
            indicador_sincrono: IndSinc::Nao,
            tipo_emissao: TpEmis::Normal,
        }
    }
}

campos!(ConfigNFe {
    modelo, set_modelo: ModeloDF;
    versao, set_versao: VersaoNF;
    versao_qr_code, set_versao_qr_code: VersaoQrCodeNF;
    indicador_sincrono, set_indicador_sincrono: IndSinc;
    tipo_emissao, set_tipo_emissao: TpEmis;
});

textos!(ConfigNFe {
    /// Identificador do CSC da NFC-e.
    id_csc, set_id_csc;
    /// Código de Segurança do Contribuinte da NFC-e.
    csc, set_csc;
});

impl ConfigNFe {
    /// Pasta das notas, conforme as opções de separação.
    pub fn caminho_nf(&self) -> PathBuf {
        self.caminho("nfe", true, true)
    }

    /// Pasta dos logs. Não é separada por data, CNPJ nem modelo.
    pub fn caminho_logs(&self) -> PathBuf {
        Path::new(self.arquivos.caminho_salvar()).join("logs")
    }

    /// Pasta dos eventos. Não é separada por modelo.
    pub fn caminho_evento(&self) -> PathBuf {
        self.caminho("evento", false, true)
    }

    pub fn caminho_consulta(&self) -> PathBuf {
        self.caminho("consulta", true, true)
    }

    fn caminho(&self, pasta: &str, por_modelo: bool, por_data: bool) -> PathBuf {
        let arquivos = &self.arquivos;
        let hoje = Local::now().date_naive();
        let (ano, mes, dia) = (hoje.year(), hoje.month(), hoje.day());
        let mut caminho = Path::new(arquivos.caminho_salvar()).join(pasta);
        if arquivos.salvar_por_cnpj() && !self.certificado.cnpj().is_empty() {
            caminho.push(self.certificado.cnpj());
        }
        if por_modelo && arquivos.salvar_por_modelo() {
            caminho.push(modelo_df_to_str(self.modelo));
        }
        if !por_data {
            return caminho;
        }
        if arquivos.salvar_por_ano_mes_dia() {
            caminho.push(format!("{ano}{mes:02}{dia:02}"));
            return caminho;
        }
        if arquivos.salvar_por_ano_mes() {
            caminho.push(format!("{ano}{mes:02}"));
        } else {
            if arquivos.salvar_por_ano() {
                caminho.push(ano.to_string());
            }
            if arquivos.salvar_por_mes() {
                caminho.push(format!("{mes:02}"));
            }
        }
        if arquivos.salvar_por_dia() {
            caminho.push(format!("{dia:02}"));
        }
        caminho
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pastas_conforme_as_opcoes() {
        let mut config = ConfigNFe::default();
        config.arquivos.set_caminho_salvar("saida");
        assert_eq!(config.caminho_nf(), Path::new("saida/nfe"));

        config.set_modelo(ModeloDF::NFCe);
        config.arquivos.set_salvar_por_modelo(true);
        config.arquivos.set_salvar_por_ano_mes(true);
        config.arquivos.set_salvar_por_ano(true);
        config.arquivos.set_salvar_por_dia(true);
        let hoje = Local::now();
        let data = hoje.format("%Y%m/%d").to_string();
        assert_eq!(config.caminho_nf(), Path::new("saida/nfe/65").join(&data));
        assert_eq!(
            config.caminho_evento(),
            Path::new("saida/evento").join(&data)
        );
        assert_eq!(config.caminho_logs(), Path::new("saida/logs"));
    }

    #[test]
    fn segredos_fora_da_depuracao() {
        let mut config = ConfigNFe::default();
        config.webservices.set_proxy_password("segredo");
        assert!(!format!("{:?}", config.webservices).contains("segredo"));
    }
}
