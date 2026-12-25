// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct Lacres {
    nlacre: String,
}

impl Lacres {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nlacre(&self) -> &str {
        &self.nlacre
    }

    pub fn set_nlacre(&mut self, nlacre: impl Into<String>) {
        self.nlacre = nlacre.into();
    }
}
