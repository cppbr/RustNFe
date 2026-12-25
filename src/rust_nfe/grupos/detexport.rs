// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::ExportInd;

#[derive(Debug, Clone, Default)]
pub struct DetExport {
    pub exportind: ExportInd,
    ndraw: String,
}

impl DetExport {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn ndraw(&self) -> &str {
        &self.ndraw
    }

    pub fn set_ndraw(&mut self, ndraw: impl Into<String>) {
        self.ndraw = ndraw.into();
    }
}
