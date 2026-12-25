// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::convnf::CIndOpCN;

/// C26 - Contranota de produtor rural (NT 2025.002 v1.60)
#[derive(Debug, Clone, Default)]
pub struct GContranotaPR {
    cindopcn: CIndOpCN,
}

impl GContranotaPR {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.cindopcn == CIndOpCN::None
    }

    pub fn cindopcn(&self) -> CIndOpCN {
        self.cindopcn
    }

    pub fn set_cindopcn(&mut self, cindopcn: CIndOpCN) {
        self.cindopcn = cindopcn;
    }
}
