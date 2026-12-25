// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::{ObsCont, ObsFisco, ProcRef};
use crate::base::container::Container;

#[derive(Debug, Clone, Default)]
pub struct InfAdic {
    pub obscont: Container<ObsCont>,
    pub obsfisco: Container<ObsFisco>,
    pub procref: Container<ProcRef>,
    infadfisco: String,
    infcpl: String,
}

impl InfAdic {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn infadfisco(&self) -> &str {
        &self.infadfisco
    }

    pub fn set_infadfisco(&mut self, infadfisco: impl Into<String>) {
        self.infadfisco = infadfisco.into();
    }

    pub fn infcpl(&self) -> &str {
        &self.infcpl
    }

    pub fn set_infcpl(&mut self, infcpl: impl Into<String>) {
        self.infcpl = infcpl.into();
    }
}
