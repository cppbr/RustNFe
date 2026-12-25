// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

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
}
