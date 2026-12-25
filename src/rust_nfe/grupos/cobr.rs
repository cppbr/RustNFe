// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::{Dup, Fat};
use crate::base::container::Container;

#[derive(Debug, Clone, Default)]
pub struct Cobr {
    pub fat: Fat,
    pub dup: Container<Dup>,
}

impl Cobr {
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}
