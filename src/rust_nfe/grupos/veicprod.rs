// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::convnf::{CondVeic, TpOp, TpRest};

#[derive(Debug, Clone, Default)]
pub struct VeicProd {
    tpop: TpOp,
    chassi: String,
    ccor: String,
    xcor: String,
    pot: String,
    cilin: String,
    pesol: String,
    pesob: String,
    nserie: String,
    tpcomb: String,
    nmotor: String,
    cmt: String,
    dist: String,
    anomod: i32,
    anofab: i32,
    tppint: String,
    tpveic: String,
    espveic: String,
    vin: String,
    condveic: CondVeic,
    cmod: String,
    ccordenatran: String,
    lota: i32,
    tprest: TpRest,
}

impl VeicProd {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn tpop(&self) -> TpOp {
        self.tpop
    }

    pub fn set_tpop(&mut self, tpop: TpOp) {
        self.tpop = tpop;
    }

    pub fn chassi(&self) -> &str {
        &self.chassi
    }

    pub fn set_chassi(&mut self, chassi: impl Into<String>) {
        self.chassi = chassi.into();
    }

    pub fn ccor(&self) -> &str {
        &self.ccor
    }

    pub fn set_ccor(&mut self, ccor: impl Into<String>) {
        self.ccor = ccor.into();
    }

    pub fn xcor(&self) -> &str {
        &self.xcor
    }

    pub fn set_xcor(&mut self, xcor: impl Into<String>) {
        self.xcor = xcor.into();
    }

    pub fn pot(&self) -> &str {
        &self.pot
    }

    pub fn set_pot(&mut self, pot: impl Into<String>) {
        self.pot = pot.into();
    }

    pub fn cilin(&self) -> &str {
        &self.cilin
    }

    pub fn set_cilin(&mut self, cilin: impl Into<String>) {
        self.cilin = cilin.into();
    }

    pub fn pesol(&self) -> &str {
        &self.pesol
    }

    pub fn set_pesol(&mut self, pesol: impl Into<String>) {
        self.pesol = pesol.into();
    }

    pub fn pesob(&self) -> &str {
        &self.pesob
    }

    pub fn set_pesob(&mut self, pesob: impl Into<String>) {
        self.pesob = pesob.into();
    }

    pub fn nserie(&self) -> &str {
        &self.nserie
    }

    pub fn set_nserie(&mut self, nserie: impl Into<String>) {
        self.nserie = nserie.into();
    }

    pub fn tpcomb(&self) -> &str {
        &self.tpcomb
    }

    pub fn set_tpcomb(&mut self, tpcomb: impl Into<String>) {
        self.tpcomb = tpcomb.into();
    }

    pub fn nmotor(&self) -> &str {
        &self.nmotor
    }

    pub fn set_nmotor(&mut self, nmotor: impl Into<String>) {
        self.nmotor = nmotor.into();
    }

    pub fn cmt(&self) -> &str {
        &self.cmt
    }

    pub fn set_cmt(&mut self, cmt: impl Into<String>) {
        self.cmt = cmt.into();
    }

    pub fn dist(&self) -> &str {
        &self.dist
    }

    pub fn set_dist(&mut self, dist: impl Into<String>) {
        self.dist = dist.into();
    }

    pub fn anomod(&self) -> i32 {
        self.anomod
    }

    pub fn set_anomod(&mut self, anomod: i32) {
        self.anomod = anomod;
    }

    pub fn anofab(&self) -> i32 {
        self.anofab
    }

    pub fn set_anofab(&mut self, anofab: i32) {
        self.anofab = anofab;
    }

    pub fn tppint(&self) -> &str {
        &self.tppint
    }

    pub fn set_tppint(&mut self, tppint: impl Into<String>) {
        self.tppint = tppint.into();
    }

    pub fn tpveic(&self) -> &str {
        &self.tpveic
    }

    pub fn set_tpveic(&mut self, tpveic: impl Into<String>) {
        self.tpveic = tpveic.into();
    }

    pub fn espveic(&self) -> &str {
        &self.espveic
    }

    pub fn set_espveic(&mut self, espveic: impl Into<String>) {
        self.espveic = espveic.into();
    }

    pub fn vin(&self) -> &str {
        &self.vin
    }

    pub fn set_vin(&mut self, vin: impl Into<String>) {
        self.vin = vin.into();
    }

    pub fn condveic(&self) -> CondVeic {
        self.condveic
    }

    pub fn set_condveic(&mut self, condveic: CondVeic) {
        self.condveic = condveic;
    }

    pub fn cmod(&self) -> &str {
        &self.cmod
    }

    pub fn set_cmod(&mut self, cmod: impl Into<String>) {
        self.cmod = cmod.into();
    }

    pub fn ccordenatran(&self) -> &str {
        &self.ccordenatran
    }

    pub fn set_ccordenatran(&mut self, ccordenatran: impl Into<String>) {
        self.ccordenatran = ccordenatran.into();
    }

    pub fn lota(&self) -> i32 {
        self.lota
    }

    pub fn set_lota(&mut self, lota: i32) {
        self.lota = lota;
    }

    pub fn tprest(&self) -> TpRest {
        self.tprest
    }

    pub fn set_tprest(&mut self, tprest: TpRest) {
        self.tprest = tprest;
    }
}
