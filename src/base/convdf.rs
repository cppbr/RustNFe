/*
Copyright 2022 João Elson
jetmorju@gmail.com

Web-site: https://cppbrasil.com.br

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
*/

/// Unidades federativas e seus códigos IBGE.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum UF {
    None = -1,
    RO = 11,
    AC = 12,
    AM = 13,
    RR = 14,
    PA = 15,
    AP = 16,
    TO = 17,
    MA = 21,
    PI = 22,
    CE = 23,
    RN = 24,
    PB = 25,
    PE = 26,
    AL = 27,
    SE = 28,
    BA = 29,
    MG = 31,
    ES = 32,
    RJ = 33,
    SP = 35,
    PR = 41,
    SC = 42,
    RS = 43,
    MS = 50,
    MT = 51,
    GO = 52,
    DF = 53,
}

/// Modelo do documento fiscal eletrônico.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ModeloDF {
    NFe = 55,
    NFCe = 65,
}

/// Ambiente de autorização do documento fiscal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(i32)]
pub enum TpAmb {
    #[default]
    None = -1,
    Producao = 1,
    Homologacao = 2,
}

/// Tipo de mensagem de log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum TipoMsgLog {
    MsgErro = 0,
    MsgEnvio = 1,
    MsgRetorno = 2,
}

/// Retorna a sigla da UF ou `"None"` quando ela não foi informada.
pub const fn uf_to_str(value: UF) -> &'static str {
    match value {
        UF::None => "None",
        UF::RO => "RO",
        UF::AC => "AC",
        UF::AM => "AM",
        UF::RR => "RR",
        UF::PA => "PA",
        UF::AP => "AP",
        UF::TO => "TO",
        UF::MA => "MA",
        UF::PI => "PI",
        UF::CE => "CE",
        UF::RN => "RN",
        UF::PB => "PB",
        UF::PE => "PE",
        UF::AL => "AL",
        UF::SE => "SE",
        UF::BA => "BA",
        UF::MG => "MG",
        UF::ES => "ES",
        UF::RJ => "RJ",
        UF::SP => "SP",
        UF::PR => "PR",
        UF::SC => "SC",
        UF::RS => "RS",
        UF::MS => "MS",
        UF::MT => "MT",
        UF::GO => "GO",
        UF::DF => "DF",
    }
}

/// Retorna o código do modelo para a tag `mod`.
pub const fn modelo_df_to_str(value: ModeloDF) -> &'static str {
    match value {
        ModeloDF::NFe => "55",
        ModeloDF::NFCe => "65",
    }
}

/// Retorna o código para a tag `tpAmb` ou uma string vazia para `TpAmb::None`.
pub const fn tp_amb_to_str(value: TpAmb) -> &'static str {
    match value {
        TpAmb::None => "",
        TpAmb::Producao => "1",
        TpAmb::Homologacao => "2",
    }
}
