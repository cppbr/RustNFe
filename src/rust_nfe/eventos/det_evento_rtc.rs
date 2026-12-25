// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use crate::base::container::Container;
use crate::base::utilitario::{para_f64, para_int};
use crate::convnf::{CMotivoEstorno, TpEvento, TpRBSN, str_to_tp_rbsn};

use crate::base::xml::XmlLeitor;

#[derive(Debug, Clone, Default)]
pub struct GControleEstoqueConsumo {
    qtde: f64,
    unidade: String,
}

impl GControleEstoqueConsumo {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn qtde(&self) -> f64 {
        self.qtde
    }

    pub fn set_qtde(&mut self, qtde: f64) {
        self.qtde = qtde;
    }

    pub fn unidade(&self) -> &str {
        &self.unidade
    }

    pub fn set_unidade(&mut self, unidade: impl Into<String>) {
        self.unidade = unidade.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct GConsumo {
    pub gcontroleestoque: GControleEstoqueConsumo,
    nitem: i32,
    vibs: f64,
    vcbs: f64,
}

impl GConsumo {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nitem(&self) -> i32 {
        self.nitem
    }

    pub fn set_nitem(&mut self, nitem: i32) {
        self.nitem = nitem;
    }

    pub fn vibs(&self) -> f64 {
        self.vibs
    }

    pub fn set_vibs(&mut self, vibs: f64) {
        self.vibs = vibs;
    }

    pub fn vcbs(&self) -> f64 {
        self.vcbs
    }

    pub fn set_vcbs(&mut self, vcbs: f64) {
        self.vcbs = vcbs;
    }
}

/// Crédito das aquisições a estornar, somente no evento 112130 (NT 2026.011)
#[derive(Debug, Clone, Default)]
pub struct GEstornoCredPerecimento {
    refnfe: String,
    vibs: f64,
    vcbs: f64,
}

impl GEstornoCredPerecimento {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn refnfe(&self) -> &str {
        &self.refnfe
    }

    pub fn set_refnfe(&mut self, refnfe: impl Into<String>) {
        self.refnfe = refnfe.into();
    }

    pub fn vibs(&self) -> f64 {
        self.vibs
    }

    pub fn set_vibs(&mut self, vibs: f64) {
        self.vibs = vibs;
    }

    pub fn vcbs(&self) -> f64 {
        self.vcbs
    }

    pub fn set_vcbs(&mut self, vcbs: f64) {
        self.vcbs = vcbs;
    }
}

#[derive(Debug, Clone, Default)]
pub struct GControleEstoquePerecimento {
    // 112130 (NT 2026.011)
    pub gestornocred: Container<GEstornoCredPerecimento>,
    qperecimento: f64,
    uperecimento: String,
    vibs: f64,
    vcbs: f64,
}

impl GControleEstoquePerecimento {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn qperecimento(&self) -> f64 {
        self.qperecimento
    }

    pub fn set_qperecimento(&mut self, qperecimento: f64) {
        self.qperecimento = qperecimento;
    }

    pub fn uperecimento(&self) -> &str {
        &self.uperecimento
    }

    pub fn set_uperecimento(&mut self, uperecimento: impl Into<String>) {
        self.uperecimento = uperecimento.into();
    }

    /// vIBS e vCBS: crédito a ser estornado, somente no evento 112130 (transporte contratado pelo fornecedor).
    /// A NT 2026.011 (teste 08/03/2027, produção 05/04/2027) os substitui por gEstornoCred, um por nota de
    /// aquisição. Com gEstornoCred preenchido, estes dois campos não são gerados.
    pub fn vibs(&self) -> f64 {
        self.vibs
    }

    pub fn set_vibs(&mut self, vibs: f64) {
        self.vibs = vibs;
    }

    pub fn vcbs(&self) -> f64 {
        self.vcbs
    }

    pub fn set_vcbs(&mut self, vcbs: f64) {
        self.vcbs = vcbs;
    }
}

#[derive(Debug, Clone, Default)]
pub struct GPerecimento {
    pub gcontroleestoque: GControleEstoquePerecimento,
    nitem: i32,
    vibs: f64,
    vcbs: f64,
    vis: f64,
}

impl GPerecimento {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nitem(&self) -> i32 {
        self.nitem
    }

    pub fn set_nitem(&mut self, nitem: i32) {
        self.nitem = nitem;
    }

    pub fn vibs(&self) -> f64 {
        self.vibs
    }

    pub fn set_vibs(&mut self, vibs: f64) {
        self.vibs = vibs;
    }

    pub fn vcbs(&self) -> f64 {
        self.vcbs
    }

    pub fn set_vcbs(&mut self, vcbs: f64) {
        self.vcbs = vcbs;
    }

    pub fn vis(&self) -> f64 {
        self.vis
    }

    /// opcional, somente no evento 112130 (NT 2026.011)
    pub fn set_vis(&mut self, vis: f64) {
        self.vis = vis;
    }
}

#[derive(Debug, Clone, Default)]
pub struct GControleEstoqueNaoFornecido {
    qnaofornecida: f64,
    unaofornecida: String,
}

impl GControleEstoqueNaoFornecido {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn qnaofornecida(&self) -> f64 {
        self.qnaofornecida
    }

    pub fn set_qnaofornecida(&mut self, qnaofornecida: f64) {
        self.qnaofornecida = qnaofornecida;
    }

    pub fn unaofornecida(&self) -> &str {
        &self.unaofornecida
    }

    pub fn set_unaofornecida(&mut self, unaofornecida: impl Into<String>) {
        self.unaofornecida = unaofornecida.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct GItemNaoFornecido {
    pub gcontroleestoque: GControleEstoqueNaoFornecido,
    nitem: i32,
    vibs: f64,
    vcbs: f64,
}

impl GItemNaoFornecido {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nitem(&self) -> i32 {
        self.nitem
    }

    pub fn set_nitem(&mut self, nitem: i32) {
        self.nitem = nitem;
    }

    pub fn vibs(&self) -> f64 {
        self.vibs
    }

    pub fn set_vibs(&mut self, vibs: f64) {
        self.vibs = vibs;
    }

    pub fn vcbs(&self) -> f64 {
        self.vcbs
    }

    pub fn set_vcbs(&mut self, vcbs: f64) {
        self.vcbs = vcbs;
    }
}

#[derive(Debug, Clone, Default)]
pub struct GControleEstoqueImobilizacao {
    qimobilizado: f64,
    uimobilizado: String,
}

impl GControleEstoqueImobilizacao {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn qimobilizado(&self) -> f64 {
        self.qimobilizado
    }

    pub fn set_qimobilizado(&mut self, qimobilizado: f64) {
        self.qimobilizado = qimobilizado;
    }

    pub fn uimobilizado(&self) -> &str {
        &self.uimobilizado
    }

    pub fn set_uimobilizado(&mut self, uimobilizado: impl Into<String>) {
        self.uimobilizado = uimobilizado.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct GImobilizacao {
    pub gcontroleestoque: GControleEstoqueImobilizacao,
    nitem: i32,
    vibs: f64,
    vcbs: f64,
}

impl GImobilizacao {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nitem(&self) -> i32 {
        self.nitem
    }

    pub fn set_nitem(&mut self, nitem: i32) {
        self.nitem = nitem;
    }

    pub fn vibs(&self) -> f64 {
        self.vibs
    }

    pub fn set_vibs(&mut self, vibs: f64) {
        self.vibs = vibs;
    }

    pub fn vcbs(&self) -> f64 {
        self.vcbs
    }

    pub fn set_vcbs(&mut self, vcbs: f64) {
        self.vcbs = vcbs;
    }
}

#[derive(Debug, Clone, Default)]
pub struct GControleEstoqueComb {
    qcomb: f64,
    ucomb: String,
}

impl GControleEstoqueComb {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn qcomb(&self) -> f64 {
        self.qcomb
    }

    pub fn set_qcomb(&mut self, qcomb: f64) {
        self.qcomb = qcomb;
    }

    pub fn ucomb(&self) -> &str {
        &self.ucomb
    }

    pub fn set_ucomb(&mut self, ucomb: impl Into<String>) {
        self.ucomb = ucomb.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct GConsumoComb {
    pub gcontroleestoque: GControleEstoqueComb,
    nitem: i32,
    vibs: f64,
    vcbs: f64,
}

impl GConsumoComb {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nitem(&self) -> i32 {
        self.nitem
    }

    pub fn set_nitem(&mut self, nitem: i32) {
        self.nitem = nitem;
    }

    pub fn vibs(&self) -> f64 {
        self.vibs
    }

    pub fn set_vibs(&mut self, vibs: f64) {
        self.vibs = vibs;
    }

    pub fn vcbs(&self) -> f64 {
        self.vcbs
    }

    pub fn set_vcbs(&mut self, vcbs: f64) {
        self.vcbs = vcbs;
    }
}

#[derive(Debug, Clone, Default)]
pub struct GCredito {
    nitem: i32,
    vcredibs: f64,
    vcredcbs: f64,
    cmotivo: CMotivoEstorno,
    xmotivo: String,
}

impl GCredito {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nitem(&self) -> i32 {
        self.nitem
    }

    pub fn set_nitem(&mut self, nitem: i32) {
        self.nitem = nitem;
    }

    pub fn vcredibs(&self) -> f64 {
        self.vcredibs
    }

    pub fn set_vcredibs(&mut self, vcredibs: f64) {
        self.vcredibs = vcredibs;
    }

    pub fn vcredcbs(&self) -> f64 {
        self.vcredcbs
    }

    pub fn set_vcredcbs(&mut self, vcredcbs: f64) {
        self.vcredcbs = vcredcbs;
    }

    /// cMotivo e xMotivo: somente no evento 211190.
    pub fn cmotivo(&self) -> CMotivoEstorno {
        self.cmotivo
    }

    pub fn set_cmotivo(&mut self, cmotivo: CMotivoEstorno) {
        self.cmotivo = cmotivo;
    }

    pub fn xmotivo(&self) -> &str {
        &self.xmotivo
    }

    pub fn set_xmotivo(&mut self, xmotivo: impl Into<String>) {
        self.xmotivo = xmotivo.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct CreditoPresumidoEvento {
    pcredpres: f64,
    vcredpres: f64,
}

impl CreditoPresumidoEvento {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn pcredpres(&self) -> f64 {
        self.pcredpres
    }

    pub fn set_pcredpres(&mut self, valor: f64) {
        self.pcredpres = valor;
    }

    pub fn vcredpres(&self) -> f64 {
        self.vcredpres
    }

    pub fn set_vcredpres(&mut self, valor: f64) {
        self.vcredpres = valor;
    }
}

#[derive(Debug, Clone, Default)]
pub struct ItemCreditoPresumidoEvento {
    pub gibscredpres: Option<CreditoPresumidoEvento>,
    pub gcbscredpres: Option<CreditoPresumidoEvento>,
    nitem: i32,
    vbccredpres: f64,
    ccredpres: String,
}

impl ItemCreditoPresumidoEvento {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nitem(&self) -> i32 {
        self.nitem
    }

    pub fn set_nitem(&mut self, valor: i32) {
        self.nitem = valor;
    }

    pub fn vbccredpres(&self) -> f64 {
        self.vbccredpres
    }

    pub fn set_vbccredpres(&mut self, valor: f64) {
        self.vbccredpres = valor;
    }

    pub fn ccredpres(&self) -> &str {
        &self.ccredpres
    }

    pub fn set_ccredpres(&mut self, valor: impl Into<String>) {
        self.ccredpres = valor.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct PagamentoVinculadoEvento {
    idtransacao: String,
    tpmeiopgto: String,
    cnpjreceb: String,
    cnpjbasepsp: String,
}

impl PagamentoVinculadoEvento {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn idtransacao(&self) -> &str {
        &self.idtransacao
    }

    pub fn set_idtransacao(&mut self, valor: impl Into<String>) {
        self.idtransacao = valor.into();
    }

    pub fn tpmeiopgto(&self) -> &str {
        &self.tpmeiopgto
    }

    pub fn set_tpmeiopgto(&mut self, valor: impl Into<String>) {
        self.tpmeiopgto = valor.into();
    }

    pub fn cnpjreceb(&self) -> &str {
        &self.cnpjreceb
    }

    pub fn set_cnpjreceb(&mut self, valor: impl Into<String>) {
        self.cnpjreceb = valor.into();
    }

    pub fn cnpjbasepsp(&self) -> &str {
        &self.cnpjbasepsp
    }

    pub fn set_cnpjbasepsp(&mut self, valor: impl Into<String>) {
        self.cnpjbasepsp = valor.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct GTribRegularEvento {
    nitem: i32,
    cstreg: String,
    cclasstribreg: String,
    paliqefetregibsuf: f64,
    vtribregibsuf: f64,
    paliqefetregibsmun: f64,
    vtribregibsmun: f64,
    paliqefetregcbs: f64,
    vtribregcbs: f64,
}

impl GTribRegularEvento {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nitem(&self) -> i32 {
        self.nitem
    }

    pub fn set_nitem(&mut self, nitem: i32) {
        self.nitem = nitem;
    }

    pub fn cstreg(&self) -> &str {
        &self.cstreg
    }

    pub fn set_cstreg(&mut self, cstreg: impl Into<String>) {
        self.cstreg = cstreg.into();
    }

    pub fn cclasstribreg(&self) -> &str {
        &self.cclasstribreg
    }

    pub fn set_cclasstribreg(&mut self, cclasstribreg: impl Into<String>) {
        self.cclasstribreg = cclasstribreg.into();
    }

    pub fn paliqefetregibsuf(&self) -> f64 {
        self.paliqefetregibsuf
    }

    pub fn set_paliqefetregibsuf(&mut self, paliqefetregibsuf: f64) {
        self.paliqefetregibsuf = paliqefetregibsuf;
    }

    pub fn vtribregibsuf(&self) -> f64 {
        self.vtribregibsuf
    }

    pub fn set_vtribregibsuf(&mut self, vtribregibsuf: f64) {
        self.vtribregibsuf = vtribregibsuf;
    }

    pub fn paliqefetregibsmun(&self) -> f64 {
        self.paliqefetregibsmun
    }

    pub fn set_paliqefetregibsmun(&mut self, paliqefetregibsmun: f64) {
        self.paliqefetregibsmun = paliqefetregibsmun;
    }

    pub fn vtribregibsmun(&self) -> f64 {
        self.vtribregibsmun
    }

    pub fn set_vtribregibsmun(&mut self, vtribregibsmun: f64) {
        self.vtribregibsmun = vtribregibsmun;
    }

    pub fn paliqefetregcbs(&self) -> f64 {
        self.paliqefetregcbs
    }

    pub fn set_paliqefetregcbs(&mut self, paliqefetregcbs: f64) {
        self.paliqefetregcbs = paliqefetregcbs;
    }

    pub fn vtribregcbs(&self) -> f64 {
        self.vtribregcbs
    }

    pub fn set_vtribregcbs(&mut self, vtribregcbs: f64) {
        self.vtribregcbs = vtribregcbs;
    }
}

#[derive(Debug, Clone, Default)]
pub struct GRefNFePagAntecipado {
    refnfe: String,
}

impl GRefNFePagAntecipado {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn refnfe(&self) -> &str {
        &self.refnfe
    }

    pub fn set_refnfe(&mut self, refnfe: impl Into<String>) {
        self.refnfe = refnfe.into();
    }
}

#[derive(Debug, Clone, Default)]
pub struct GPagAntecipadoEvento {
    pub grefnfe: Container<GRefNFePagAntecipado>,
    nitem: i32,
}

impl GPagAntecipadoEvento {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nitem(&self) -> i32 {
        self.nitem
    }

    pub fn set_nitem(&mut self, nitem: i32) {
        self.nitem = nitem;
    }
}

#[derive(Debug, Clone, Default)]
pub struct GCredPresOperEstorno {
    nitem: i32,
    vcredpresibs: f64,
    vcredprescbs: f64,
}

impl GCredPresOperEstorno {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nitem(&self) -> i32 {
        self.nitem
    }

    pub fn set_nitem(&mut self, nitem: i32) {
        self.nitem = nitem;
    }

    pub fn vcredpresibs(&self) -> f64 {
        self.vcredpresibs
    }

    pub fn set_vcredpresibs(&mut self, vcredpresibs: f64) {
        self.vcredpresibs = vcredpresibs;
    }

    pub fn vcredprescbs(&self) -> f64 {
        self.vcredprescbs
    }

    pub fn set_vcredprescbs(&mut self, vcredprescbs: f64) {
        self.vcredprescbs = vcredprescbs;
    }
}

#[derive(Debug, Clone, Default)]
pub struct GCreditoCBS {
    nitem: i32,
    vcredcbs: f64,
}

impl GCreditoCBS {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nitem(&self) -> i32 {
        self.nitem
    }

    pub fn set_nitem(&mut self, nitem: i32) {
        self.nitem = nitem;
    }

    pub fn vcredcbs(&self) -> f64 {
        self.vcredcbs
    }

    pub fn set_vcredcbs(&mut self, vcredcbs: f64) {
        self.vcredcbs = vcredcbs;
    }
}

#[derive(Debug, Clone, Default)]
pub struct GTribIBS {
    nitem: i32,
    vbc: f64,
    cst: String,
    cclasstrib: String,
    paliqefetibsuf: f64,
    vtribibsuf: f64,
    paliqefetibsmun: f64,
    vtribibsmun: f64,
}

impl GTribIBS {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nitem(&self) -> i32 {
        self.nitem
    }

    pub fn set_nitem(&mut self, nitem: i32) {
        self.nitem = nitem;
    }

    pub fn vbc(&self) -> f64 {
        self.vbc
    }

    pub fn set_vbc(&mut self, vbc: f64) {
        self.vbc = vbc;
    }

    pub fn cst(&self) -> &str {
        &self.cst
    }

    pub fn set_cst(&mut self, cst: impl Into<String>) {
        self.cst = cst.into();
    }

    pub fn cclasstrib(&self) -> &str {
        &self.cclasstrib
    }

    pub fn set_cclasstrib(&mut self, cclasstrib: impl Into<String>) {
        self.cclasstrib = cclasstrib.into();
    }

    pub fn paliqefetibsuf(&self) -> f64 {
        self.paliqefetibsuf
    }

    pub fn set_paliqefetibsuf(&mut self, paliqefetibsuf: f64) {
        self.paliqefetibsuf = paliqefetibsuf;
    }

    pub fn vtribibsuf(&self) -> f64 {
        self.vtribibsuf
    }

    pub fn set_vtribibsuf(&mut self, vtribibsuf: f64) {
        self.vtribibsuf = vtribibsuf;
    }

    pub fn paliqefetibsmun(&self) -> f64 {
        self.paliqefetibsmun
    }

    pub fn set_paliqefetibsmun(&mut self, paliqefetibsmun: f64) {
        self.paliqefetibsmun = paliqefetibsmun;
    }

    pub fn vtribibsmun(&self) -> f64 {
        self.vtribibsmun
    }

    pub fn set_vtribibsmun(&mut self, vtribibsmun: f64) {
        self.vtribibsmun = vtribibsmun;
    }
}

#[derive(Debug, Clone, Default)]
pub struct GPercParticipacao {
    nocor: i32,
    cufentegov: i32,
    cmunentegov: i32,
    cuniao: i32,
    pparticipacao: f64,
}

impl GPercParticipacao {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nocor(&self) -> i32 {
        self.nocor
    }

    pub fn set_nocor(&mut self, nocor: i32) {
        self.nocor = nocor;
    }

    pub fn cufentegov(&self) -> i32 {
        self.cufentegov
    }

    pub fn set_cufentegov(&mut self, cufentegov: i32) {
        self.cufentegov = cufentegov;
    }

    pub fn cmunentegov(&self) -> i32 {
        self.cmunentegov
    }

    pub fn set_cmunentegov(&mut self, cmunentegov: i32) {
        self.cmunentegov = cmunentegov;
    }

    pub fn cuniao(&self) -> i32 {
        self.cuniao
    }

    pub fn set_cuniao(&mut self, cuniao: i32) {
        self.cuniao = cuniao;
    }

    pub fn pparticipacao(&self) -> f64 {
        self.pparticipacao
    }

    pub fn set_pparticipacao(&mut self, pparticipacao: f64) {
        self.pparticipacao = pparticipacao;
    }
}

#[derive(Debug, Clone, Default)]
pub struct GTribItemSN {
    nitem: i32,
    vrbsnitem: f64,
    tprbsn: TpRBSN,
    pibssn: f64,
    vibssn: f64,
    pcbssn: f64,
    vcbssn: f64,
    vibspendsusp: f64,
    vcbspendsusp: f64,
}

impl GTribItemSN {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn nitem(&self) -> i32 {
        self.nitem
    }

    pub fn set_nitem(&mut self, nitem: i32) {
        self.nitem = nitem;
    }

    pub fn vrbsnitem(&self) -> f64 {
        self.vrbsnitem
    }

    pub fn set_vrbsnitem(&mut self, vrbsnitem: f64) {
        self.vrbsnitem = vrbsnitem;
    }

    pub fn tprbsn(&self) -> TpRBSN {
        self.tprbsn
    }

    pub fn set_tprbsn(&mut self, tprbsn: TpRBSN) {
        self.tprbsn = tprbsn;
    }

    pub fn pibssn(&self) -> f64 {
        self.pibssn
    }

    pub fn set_pibssn(&mut self, pibssn: f64) {
        self.pibssn = pibssn;
    }

    pub fn vibssn(&self) -> f64 {
        self.vibssn
    }

    pub fn set_vibssn(&mut self, vibssn: f64) {
        self.vibssn = vibssn;
    }

    pub fn pcbssn(&self) -> f64 {
        self.pcbssn
    }

    pub fn set_pcbssn(&mut self, pcbssn: f64) {
        self.pcbssn = pcbssn;
    }

    pub fn vcbssn(&self) -> f64 {
        self.vcbssn
    }

    pub fn set_vcbssn(&mut self, vcbssn: f64) {
        self.vcbssn = vcbssn;
    }

    pub fn vibspendsusp(&self) -> f64 {
        self.vibspendsusp
    }

    pub fn set_vibspendsusp(&mut self, vibspendsusp: f64) {
        self.vibspendsusp = vibspendsusp;
    }

    pub fn vcbspendsusp(&self) -> f64 {
        self.vcbspendsusp
    }

    pub fn set_vcbspendsusp(&mut self, vcbspendsusp: f64) {
        self.vcbspendsusp = vcbspendsusp;
    }
}

#[derive(Debug, Clone, Default)]
pub struct GTotalSN {
    vrbsntot: f64,
    vibssntot: f64,
    vibssntotpendsusp: f64,
    vcbssntot: f64,
    vcbssntotpendsusp: f64,
}

impl GTotalSN {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn vrbsntot(&self) -> f64 {
        self.vrbsntot
    }

    pub fn set_vrbsntot(&mut self, vrbsntot: f64) {
        self.vrbsntot = vrbsntot;
    }

    pub fn vibssntot(&self) -> f64 {
        self.vibssntot
    }

    pub fn set_vibssntot(&mut self, vibssntot: f64) {
        self.vibssntot = vibssntot;
    }

    pub fn vibssntotpendsusp(&self) -> f64 {
        self.vibssntotpendsusp
    }

    pub fn set_vibssntotpendsusp(&mut self, vibssntotpendsusp: f64) {
        self.vibssntotpendsusp = vibssntotpendsusp;
    }

    pub fn vcbssntot(&self) -> f64 {
        self.vcbssntot
    }

    pub fn set_vcbssntot(&mut self, vcbssntot: f64) {
        self.vcbssntot = vcbssntot;
    }

    pub fn vcbssntotpendsusp(&self) -> f64 {
        self.vcbssntotpendsusp
    }

    pub fn set_vcbssntotpendsusp(&mut self, vcbssntotpendsusp: f64) {
        self.vcbssntotpendsusp = vcbssntotpendsusp;
    }
}

#[derive(Debug, Clone)]
pub struct DetEventoRTC {
    // 112120
    pub gconsumo: Container<GConsumo>,
    // 112130 e 211124
    pub gperecimento: Container<GPerecimento>,
    // 112140
    pub gitemnaofornecido: Container<GItemNaoFornecido>,
    // 211130
    pub gimobilizacao: Container<GImobilizacao>,
    // 211140 e 211144
    pub gconsumocomb: Container<GConsumoComb>,
    // 211150, 211154, 211158 e 211190
    pub gcredito: Container<GCredito>,
    // 211110
    pub gcredpresoper: Container<ItemCreditoPresumidoEvento>,
    pub gpgto: PagamentoVinculadoEvento,
    // 412140
    pub gtribitemsn: Container<GTribItemSN>,
    // 412140
    pub gtotalsn: GTotalSN,
    // 112124, opcional
    pub gtribregular: Container<GTribRegularEvento>,
    // 112160
    pub gpagantecipado: Container<GPagAntecipadoEvento>,
    // 211114 e 211118, tag gCredPresOper
    pub gcredpresoperestorno: Container<GCredPresOperEstorno>,
    // 211122
    pub gcreditocbs: Container<GCreditoCBS>,
    // 211170
    pub gtribibs: Container<GTribIBS>,
    // 211180
    pub gpercparticipacao: Container<GPercParticipacao>,
    indaceitacao: i32,
    dpreventrega: Option<String>,
    tpeventoaut: TpEvento,
    dperda: Option<String>,
    idevento: String,
    xdecpag: String,
    xobs: String,
}

impl Default for DetEventoRTC {
    fn default() -> Self {
        Self {
            gconsumo: Default::default(),
            gperecimento: Default::default(),
            gitemnaofornecido: Default::default(),
            gimobilizacao: Default::default(),
            gconsumocomb: Default::default(),
            gcredito: Default::default(),
            gcredpresoper: Default::default(),
            gpgto: Default::default(),
            gtribitemsn: Default::default(),
            gtotalsn: Default::default(),
            gtribregular: Default::default(),
            gpagantecipado: Default::default(),
            gcredpresoperestorno: Default::default(),
            gcreditocbs: Default::default(),
            gtribibs: Default::default(),
            gpercparticipacao: Default::default(),
            indaceitacao: -1,
            dpreventrega: Default::default(),
            tpeventoaut: Default::default(),
            dperda: Default::default(),
            idevento: Default::default(),
            xdecpag: Default::default(),
            xobs: Default::default(),
        }
    }
}

impl DetEventoRTC {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn indaceitacao(&self) -> i32 {
        self.indaceitacao
    }

    pub fn set_indaceitacao(&mut self, valor: i32) {
        self.indaceitacao = valor;
    }

    pub fn dpreventrega(&self) -> Option<&str> {
        self.dpreventrega.as_deref()
    }

    pub fn set_dpreventrega(&mut self, valor: Option<String>) {
        self.dpreventrega = valor;
    }

    pub fn tpeventoaut(&self) -> TpEvento {
        self.tpeventoaut
    }

    pub fn set_tpeventoaut(&mut self, valor: TpEvento) {
        self.tpeventoaut = valor;
    }

    /// Data do perecimento, perda, roubo ou furto, eventos 112130 e 211124 (NT 2026.011). Só é gerada se
    /// informada: passa a ser exigida em 08/03/2027 (teste) e 05/04/2027 (produção).
    pub fn dperda(&self) -> Option<&str> {
        self.dperda.as_deref()
    }

    pub fn set_dperda(&mut self, dperda: Option<String>) {
        self.dperda = dperda;
    }

    /// Id do evento a estornar, eventos 211118, 211144 e 211154: "ID" + tpEvento + chave + nSeqEvento.
    pub fn idevento(&self) -> &str {
        &self.idevento
    }

    pub fn set_idevento(&mut self, idevento: impl Into<String>) {
        self.idevento = idevento.into();
    }

    /// Declaração de pagamento ao fornecedor, evento 211110 (NT 2026.011). Informar somente quando a
    /// tabela cCredPres exigir (indDecPag), com o literal de textoDeclaracaoPagamento().
    pub fn xdecpag(&self) -> &str {
        &self.xdecpag
    }

    pub fn set_xdecpag(&mut self, xdecpag: impl Into<String>) {
        self.xdecpag = xdecpag.into();
    }

    /// Texto exigido em `xDecPag`, literal da NT 2026.011.
    pub fn texto_declaracao_pagamento() -> &'static str {
        "Declaro, para fins de apropriação do crédito presumido solicitado, relativo à operação registrada no documento fiscal eletrônico a que se refere este evento: I - já ter efetuado o pagamento integral do valor da operação ao fornecedor, nos termos do art. 126, § 5º, II, da Lei Complementar nº 214, de 16 de janeiro de 2025; II - estar ciente de que a prestação de declaração falsa sujeita-me às penalidades administrativas e sanções penais previstas na legislação, sem prejuízo do estorno do crédito indevidamente apropriado com os acréscimos legais."
    }

    /// Observação dos eventos 412150 e 412154, gerados pelo Fisco, somente leitura (NT 2026.011).
    pub fn xobs(&self) -> &str {
        &self.xobs
    }

    pub fn set_xobs(&mut self, xobs: impl Into<String>) {
        self.xobs = xobs.into();
    }

    /// Lê xObs na posição atual; false se o elemento for outro.
    pub(crate) fn ler_desembaraco(&mut self, xml: &mut XmlLeitor) -> bool {
        if xml.nome() != "xObs" {
            return false;
        }
        self.set_xobs(xml.ler_texto());
        true
    }

    /// Lê gTribItemSN ou gTotalSN na posição atual; false se o elemento não for um deles.
    pub(crate) fn ler_tributacao_sn(&mut self, xml: &mut XmlLeitor) -> bool {
        if xml.nome() == "gTribItemSN" {
            let item = &mut self.gtribitemsn.obj;
            item.set_nitem(para_int(&xml.atributo("nItem")));
            while xml.proximo_inicio() {
                let nome = xml.nome().to_string();
                let valor = xml.ler_texto();
                if nome == "vRBSNitem" {
                    item.set_vrbsnitem(para_f64(&valor));
                } else if nome == "tpRBSN" {
                    item.set_tprbsn(str_to_tp_rbsn(&valor));
                } else if nome == "pIBSSN" {
                    item.set_pibssn(para_f64(&valor));
                } else if nome == "vIBSSN" {
                    item.set_vibssn(para_f64(&valor));
                } else if nome == "pCBSSN" {
                    item.set_pcbssn(para_f64(&valor));
                } else if nome == "vCBSSN" {
                    item.set_vcbssn(para_f64(&valor));
                } else if nome == "vIBSPendSusp" {
                    item.set_vibspendsusp(para_f64(&valor));
                } else if nome == "vCBSPendSusp" {
                    item.set_vcbspendsusp(para_f64(&valor));
                }
            }
            self.gtribitemsn.add();
            return true;
        }
        if xml.nome() == "gTotalSN" {
            while xml.proximo_inicio() {
                let nome = xml.nome().to_string();
                let valor = xml.ler_texto();
                if nome == "vRBSNtot" {
                    self.gtotalsn.set_vrbsntot(para_f64(&valor));
                } else if nome == "vIBSSNtot" {
                    self.gtotalsn.set_vibssntot(para_f64(&valor));
                } else if nome == "vIBSSNtotPendSusp" {
                    self.gtotalsn.set_vibssntotpendsusp(para_f64(&valor));
                } else if nome == "vCBSSNtot" {
                    self.gtotalsn.set_vcbssntot(para_f64(&valor));
                } else if nome == "vCBSSNtotPendSusp" {
                    self.gtotalsn.set_vcbssntotpendsusp(para_f64(&valor));
                }
            }
            return true;
        }
        false
    }
}
