// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Default)]
pub struct Compra {
    xnemp: String,
    xped: String,
    xcont: String,
}

impl Compra {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn xnemp(&self) -> &str {
        &self.xnemp
    }

    pub fn set_xnemp(&mut self, xnemp: impl Into<String>) {
        self.xnemp = xnemp.into();
    }

    pub fn xped(&self) -> &str {
        &self.xped
    }

    pub fn set_xped(&mut self, xped: impl Into<String>) {
        self.xped = xped.into();
    }

    pub fn xcont(&self) -> &str {
        &self.xcont
    }

    pub fn set_xcont(&mut self, xcont: impl Into<String>) {
        self.xcont = xcont.into();
    }
}
