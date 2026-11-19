// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::{IbsCbsTot, IcmsTot, IsTot, IssQNtot, RetTrib};

#[derive(Debug, Default)]
pub struct Total {
    pub icmstot: IcmsTot,
    pub issqntot: IssQNtot,
    pub rettrib: RetTrib,
    pub istot: IsTot,
    pub ibscbstot: IbsCbsTot,
    vnftot: f64,
}

impl Total {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vnftot(&self) -> f64 {
        self.vnftot
    }

    pub fn set_vnftot(&mut self, vnftot: f64) {
        self.vnftot = vnftot;
    }
}
