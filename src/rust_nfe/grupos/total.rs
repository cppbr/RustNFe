// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::{IbsCbsTot, IcmsTot, IsTot, IssQNtot, RetTrib};

#[derive(Debug, Clone, Default)]
pub struct Total {
    pub icmstot: IcmsTot,
    pub issqntot: IssQNtot,
    pub rettrib: RetTrib,
    // W31
    pub istot: IsTot,
    // W34
    pub ibscbstot: IbsCbsTot,
    vprodliqtot_informado: bool,
    // W01a
    vprodliqtot: f64,
    // W60
    vnftot: f64,
}

impl Total {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Soma de prod/vProdLiq dos itens (NT 2026.008). O zero informado é gerado.
    pub fn has_vprodliqtot(&self) -> bool {
        self.vprodliqtot_informado
    }

    pub fn vprodliqtot(&self) -> f64 {
        self.vprodliqtot
    }

    pub fn set_vprodliqtot(&mut self, vprodliqtot: f64) {
        self.vprodliqtot_informado = true;
        self.vprodliqtot = vprodliqtot;
    }

    pub fn vnftot(&self) -> f64 {
        self.vnftot
    }

    pub fn set_vnftot(&mut self, vnftot: f64) {
        self.vnftot = vnftot;
    }
}
