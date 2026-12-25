// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use roxmltree::Document;

/// Grupo suplementar da NF-e, com QR Code e endereço de consulta.
#[derive(Debug, Clone, Default)]
pub struct InfNFeSupl {
    qrcode: String,
    urlchave: String,
}

impl InfNFeSupl {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn qrcode(&self) -> &str {
        &self.qrcode
    }

    pub fn set_qrcode(&mut self, qrcode: impl Into<String>) {
        self.qrcode = qrcode.into();
    }

    pub fn urlchave(&self) -> &str {
        &self.urlchave
    }

    pub fn set_urlchave(&mut self, urlchave: impl Into<String>) {
        self.urlchave = urlchave.into();
    }

    /// Lê o grupo do XML da nota. Sem o grupo, os campos ficam vazios.
    pub(crate) fn ler_trecho(&mut self, xml: &str) -> Result<(), String> {
        let documento = Document::parse(xml).map_err(|erro| format!("XML inválido: {erro}"))?;
        let texto = |nome: &str| {
            documento
                .descendants()
                .find(|no| {
                    no.tag_name().name() == nome
                        && no
                            .parent_element()
                            .is_some_and(|pai| pai.tag_name().name() == "infNFeSupl")
                })
                .and_then(|no| no.text())
                .unwrap_or_default()
                .to_string()
        };
        self.qrcode = texto("qrCode");
        self.urlchave = texto("urlChave");
        Ok(())
    }
}
