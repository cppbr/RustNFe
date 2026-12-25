// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::{ObsCont, ObsFisco};

#[derive(Debug, Clone, Default)]
pub struct ObsItem {
    pub obscont: ObsCont,
    pub obsfisco: ObsFisco,
}

impl ObsItem {
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}
