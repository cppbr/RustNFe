// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::grupos::{
    GCredPres, GDevTrib, GDif, GIBSCBS, GIBSCBSMono, GIdentificacaoAdicional, GRed,
};
use super::{ConfigNFe, InfNFe, ProtNFe, UrlNFe};
use crate::base::certificado::Certificado;
use crate::base::convdf::{
    ModeloDF, TpAmb, UF, int_to_uf, modelo_df_to_str, tp_amb_to_str, uf_to_str,
};
use crate::base::utilitario::{
    FormatoData, data_para_str, decimal, formatar_data, left, mid, para_int, quase_zero, right,
    zeros_a_esquerda,
};
use crate::base::xml::XmlEscritor;
use crate::convnf::{
    CAtivSN, CRegTrib, Crt, CsosnICMS, CstCOFINS, CstICMS, CstIPI, CstPIS, FinNFe, IdDest,
    IndAutomotor, IndBemMovelUsado, IndDeduzDeson, IndDoacao, IndEscala, IndFinal, IndIEDest,
    IndIntermed, IndPag, IndRefPerda, IndTransicao408, ModBC, ModBCST, ModFrete, MotDesICMS,
    MotRedAdRem, Orig, TBand, TpAto, TpCredPresIBSZFM, TpEmis, TpIdentProd, TpIntegra, TpNFCredito,
    TpNFDebito, TpOp, TpRegimeIBSCBS, VersaoQrCodeNF, c_ativ_sn_to_str, c_ind_op_cn_to_str,
    c_reg_trib_to_str, cond_veic_to_str, crt_to_str, csosn_icms_to_str, cst_cofins_to_str,
    cst_icms_to_str, cst_ipi_to_str, cst_pis_to_str, fin_nfe_to_str, id_dest_to_str,
    ind_automotor_to_str, ind_bem_movel_usado_to_str, ind_deduz_deson_to_str, ind_doacao_to_str,
    ind_escala_to_str, ind_final_to_str, ind_ie_dest_to_str, ind_import_to_str,
    ind_incentivo_to_str, ind_intermed_to_str, ind_iss_to_str, ind_pag_to_str, ind_pres_to_str,
    ind_proc_to_str, ind_ref_perda_to_str, ind_tot_to_str, ind_transicao408_to_str,
    mod_bc_st_to_str, mod_bc_to_str, mod_frete_to_str, mot_des_icms_to_str, mot_red_ad_rem_to_str,
    orig_to_str, proc_emi_to_str, t_band_to_str, t_pag_to_str, tp_alc_zfm_cbs_to_str,
    tp_arma_to_str, tp_ato_to_str, tp_cred_pres_ibs_zfm_to_str, tp_emis_to_str, tp_ente_gov_to_str,
    tp_ident_prod_to_str, tp_imp_to_str, tp_integra_to_str, tp_intermedio_to_str,
    tp_nf_credito_to_str, tp_nf_debito_to_str, tp_nf_to_str, tp_op_to_str, tp_oper_gov_to_str,
    tp_regime_ibscbs_to_str, tp_rest_to_str, tp_via_transp_to_str, versao_qr_code_nf_to_str,
};
use sha1::{Digest, Sha1};

/// Namespace dos documentos da NF-e.
pub(crate) const NAMESPACE_NFE: &str = "http://www.portalfiscal.inf.br/nfe";

/// Gera o XML da nota no leiaute 4.00.
pub(crate) struct XmlWrite<'a> {
    infnfe: &'a InfNFe,
    config: &'a ConfigNFe,
    xmlw: XmlEscritor,
}

impl<'a> XmlWrite<'a> {
    pub fn new(infnfe: &'a InfNFe, config: &'a ConfigNFe) -> Self {
        Self {
            infnfe,
            config,
            xmlw: XmlEscritor::new(),
        }
    }

    /// Devolve o XML ou o motivo da recusa.
    pub fn gerar(mut self) -> Result<String, String> {
        let agropecuario = &self.infnfe.agropecuario;
        if agropecuario.defensivo.count() > 20 {
            return Err("O grupo agropecuario aceita até 20 defensivos.".into());
        }
        if !agropecuario.defensivo.is_empty() && !agropecuario.guiatransito.is_empty() {
            return Err("Informe defensivos ou guia de trânsito no grupo agropecuario.".into());
        }
        self.validar_rtc()?;

        self.xmlw.abrir("NFe");
        self.xmlw.atributo("xmlns", NAMESPACE_NFE);
        self.inf_nfe();
        self.inf_nfe_supl_online()?;
        Ok(self.xmlw.concluir())
    }

    /// Versão do QR Code aplicável à nota.
    pub fn versao_qr_code(infnfe: &InfNFe, config: &ConfigNFe) -> VersaoQrCodeNF {
        if infnfe.ide.usa_danfe_simplificado_tipo2() {
            return VersaoQrCodeNF::V300;
        }
        if !infnfe.emit.cpf().is_empty() && int_to_uf(infnfe.ide.cuf()) != UF::PR {
            return VersaoQrCodeNF::V300;
        }
        config.versao_qr_code()
    }

    /// Suplemento da emissão normal. A emissão off-line inclui o dela ao assinar.
    fn inf_nfe_supl_online(&mut self) -> Result<(), String> {
        let ide = &self.infnfe.ide;
        if ide.r#mod() != ModeloDF::NFCe && !ide.usa_danfe_simplificado_tipo2() {
            return Ok(());
        }
        let versao = Self::versao_qr_code(self.infnfe, self.config);
        if emissao_offline(versao, ide.tpemis()) {
            return Ok(());
        }

        let mut parametros = format!(
            "{}|{}|{}",
            mid(self.infnfe.id(), 3, -1),
            left(versao_qr_code_nf_to_str(versao), 1),
            tp_amb_to_str(ide.tpamb())
        );
        if versao != VersaoQrCodeNF::V300 {
            parametros.push('|');
            parametros.push_str(&id_csc(self.config));
            let hash = hash_csc(&parametros, self.config.csc());
            parametros.push('|');
            parametros.push_str(&hash);
        }
        let supl = inf_nfe_supl(ide.cuf(), ide.tpamb(), versao, &parametros)?;
        self.xmlw.trecho(&supl);
        Ok(())
    }
    fn inf_nfe(&mut self) {
        let infnfe = self.infnfe;
        // infNFe - A01
        self.xmlw.abrir("infNFe");
        self.xmlw.atributo("versao", infnfe.versao());
        self.xmlw.atributo("Id", infnfe.id());
        self.ide();
        self.emit();
        self.avulsa();
        self.dest();
        self.retirada();
        self.entrega();
        self.aut_xml();
        self.det();
        self.total();
        self.transp();
        self.cobr();
        self.pag();
        self.inf_intermed();
        self.inf_adic();
        self.exporta();
        self.compra();
        self.cana();
        self.inf_resp_tec();
        self.agropecuario();
        self.xmlw.fechar();
    }

    fn ide(&mut self) {
        let infnfe = self.infnfe;
        // ide - B01
        let ide = &infnfe.ide;
        self.xmlw.abrir("ide");
        self.xmlw.texto("cUF", &ide.cuf().to_string());
        self.xmlw
            .texto("cNF", &zeros_a_esquerda(&ide.cnf().to_string(), 8));
        self.xmlw.texto("natOp", ide.natop());
        self.xmlw.texto("mod", modelo_df_to_str(ide.r#mod()));
        self.xmlw.texto("serie", &ide.serie().to_string());
        self.xmlw.texto("nNF", &ide.nnf().to_string());
        self.xmlw
            .texto("dhEmi", &data_para_str(ide.dhemi(), FormatoData::Iso));
        if ide.r#mod() == ModeloDF::NFe && ide.dhsaient().is_some() {
            self.xmlw
                .texto("dhSaiEnt", &data_para_str(ide.dhsaient(), FormatoData::Iso));
        }
        // B10a - não informar para a NFC-e
        if ide.r#mod() == ModeloDF::NFe && ide.dpreventrega().is_some() {
            self.xmlw
                .texto("dPrevEntrega", ide.dpreventrega().unwrap_or_default());
        }
        self.xmlw.texto("tpNF", tp_nf_to_str(ide.tpnf()));
        self.xmlw.texto("idDest", id_dest_to_str(ide.iddest()));
        self.xmlw.texto("cMunFG", &ide.cmunfg().to_string());
        if ide.cmunfgibs() > 0 {
            // B12a
            self.xmlw.texto("cMunFGIBS", &ide.cmunfgibs().to_string());
        }
        self.xmlw.texto("tpImp", tp_imp_to_str(ide.tpimp()));
        self.xmlw.texto("tpEmis", tp_emis_to_str(ide.tpemis()));
        self.xmlw.texto("cDV", ide.cdv());
        self.xmlw.texto("tpAmb", tp_amb_to_str(ide.tpamb()));
        self.xmlw.texto("finNFe", fin_nfe_to_str(ide.finnfe()));
        if ide.tpnfdebito() != TpNFDebito::None {
            // B25.1
            self.xmlw
                .texto("tpNFDebito", tp_nf_debito_to_str(ide.tpnfdebito()));
        }
        if ide.tpnfcredito() != TpNFCredito::None {
            // B25.2
            self.xmlw
                .texto("tpNFCredito", tp_nf_credito_to_str(ide.tpnfcredito()));
        }
        self.xmlw
            .texto("indFinal", ind_final_to_str(ide.indfinal()));
        self.xmlw.texto("indPres", ind_pres_to_str(ide.indpres()));
        if ide.indintermed() != IndIntermed::None {
            self.xmlw
                .texto("indIntermed", ind_intermed_to_str(ide.indintermed()));
        }
        if !ide.cindop().is_empty() {
            // B25d
            self.xmlw.texto("cIndOp", ide.cindop());
        }
        self.xmlw.texto("procEmi", proc_emi_to_str(ide.procemi()));
        self.xmlw.texto("verProc", ide.verproc());
        if ide.dhcont().is_some() || !ide.xjust().is_empty() {
            self.xmlw
                .texto("dhCont", &data_para_str(ide.dhcont(), FormatoData::Iso));
            self.xmlw.texto("xJust", ide.xjust());
        }
        // grupo Documento fiscal referenciado
        self.n_fref();
        // gCompraGov - BB01
        let compra_gov = &ide.gcompragov;
        if !compra_gov.is_empty() {
            self.xmlw.abrir("gCompraGov");
            self.xmlw
                .texto("tpEnteGov", tp_ente_gov_to_str(compra_gov.tpentegov()));
            self.xmlw
                .texto("pRedutor", &decimal(compra_gov.predutor(), 4));
            self.xmlw
                .texto("tpOperGov", tp_oper_gov_to_str(compra_gov.tpopergov()));
            for chave in compra_gov.refdfeant() {
                self.xmlw.texto("refDFeAnt", chave);
            }
            self.xmlw.fechar();
        }
        // gPagAntecipado - BC01
        if !ide.gpagantecipado.is_empty() {
            self.xmlw.abrir("gPagAntecipado");
            for chave in ide.gpagantecipado.refnfe() {
                self.xmlw.texto("refNFe", chave);
            }
            self.xmlw.fechar();
        }
        self.xmlw.fechar();
    }

    fn n_fref(&mut self) {
        let infnfe = self.infnfe;
        // NFref - BA01 - container 0-500
        if infnfe.ide.nfref.count() > 0 {
            for i in 0..infnfe.ide.nfref.count() {
                let nfref = &infnfe.ide.nfref[i];
                let ref_nf = &nfref.refnf;
                let ref_nfp = &nfref.refnfp;
                let ref_ecf = &nfref.refecf;
                self.xmlw.abrir("NFref");
                if !nfref.refnfe().is_empty() {
                    self.xmlw.texto("refNFe", nfref.refnfe());
                }
                if !nfref.refnfesig().is_empty() {
                    self.xmlw.texto("refNFeSig", nfref.refnfesig());
                }
                // grupo refNF - nota 1/1A
                // se exitir uma numeração
                if ref_nf.nnf() > 0 {
                    self.xmlw.abrir("refNF");
                    self.xmlw.texto("cUF", &ref_nf.cuf().to_string());
                    self.xmlw.texto("AAMM", ref_nf.aamm());
                    self.xmlw.texto("CNPJ", ref_nf.cnpj());
                    self.xmlw.texto("mod", ref_nf.r#mod());
                    self.xmlw.texto("serie", &ref_nf.serie().to_string());
                    self.xmlw.texto("nNF", &ref_nf.nnf().to_string());
                    self.xmlw.fechar();
                }
                // grupo refNFP - Informações da NF de produtor rural referenciada
                // se exitir uma numeração
                if ref_nfp.nnf() > 0 {
                    self.xmlw.abrir("refNFP");
                    self.xmlw.texto("cUF", &ref_nfp.cuf().to_string());
                    self.xmlw.texto("AAMM", ref_nfp.aamm());
                    if !ref_nfp.cnpj().is_empty() {
                        self.xmlw.texto("CNPJ", ref_nfp.cnpj());
                    } else {
                        self.xmlw.texto("CPF", ref_nfp.cpf());
                    }
                    self.xmlw.texto("IE", ref_nfp.ie());
                    self.xmlw.texto("mod", ref_nfp.r#mod());
                    self.xmlw.texto("serie", &ref_nfp.serie().to_string());
                    self.xmlw.texto("nNF", &ref_nfp.nnf().to_string());
                    self.xmlw.fechar();
                }
                // CTe
                if !nfref.refcte().is_empty() {
                    self.xmlw.texto("refCTe", nfref.refcte());
                }
                // grupo refECF - Informações do Cupom Fiscal referenciado
                if !ref_ecf.r#mod().is_empty() {
                    self.xmlw.abrir("refECF");
                    self.xmlw.texto("mod", ref_ecf.r#mod());
                    self.xmlw.texto("nECF", ref_ecf.necf());
                    self.xmlw.texto("nCOO", ref_ecf.ncoo());
                    self.xmlw.fechar();
                }
                self.xmlw.fechar();
            }
        }
    }

    fn emit(&mut self) {
        let infnfe = self.infnfe;
        // emit - C01
        let emit = &infnfe.emit;
        let ender_emit = &emit.enderemit;
        self.xmlw.abrir("emit");
        if !emit.cnpj().is_empty() {
            self.xmlw.texto("CNPJ", emit.cnpj());
        }
        if !emit.cpf().is_empty() {
            self.xmlw.texto("CPF", emit.cpf());
        }
        self.xmlw.texto("xNome", emit.xnome());
        if !emit.xfant().is_empty() {
            self.xmlw.texto("xFant", emit.xfant());
        }
        // enderEmit - C05
        self.xmlw.abrir("enderEmit");
        self.xmlw.texto("xLgr", ender_emit.xlgr());
        self.xmlw.texto("nro", ender_emit.nrotexto());
        if !ender_emit.xcpl().is_empty() {
            self.xmlw.texto("xCpl", ender_emit.xcpl());
        }
        self.xmlw.texto("xBairro", ender_emit.xbairro());
        self.xmlw.texto("cMun", &ender_emit.cmun().to_string());
        self.xmlw.texto("xMun", ender_emit.xmun());
        self.xmlw.texto("UF", ender_emit.uf());
        // sem CEP informado gera "0", que o schema recusa
        self.xmlw.texto(
            "CEP",
            &format!(
                "{:0>1$}",
                ender_emit.cep(),
                if ender_emit.cep() > 0 { 8 } else { 1 }
            ),
        );
        if ender_emit.cpais() > 0 {
            self.xmlw.texto("cPais", &ender_emit.cpais().to_string());
        }
        if !ender_emit.xpais().is_empty() {
            self.xmlw.texto("xPais", ender_emit.xpais());
        }
        if !ender_emit.fone().is_empty() {
            self.xmlw.texto("fone", ender_emit.fone());
        }
        self.xmlw.fechar();
        if !emit.ie().is_empty() {
            self.xmlw.texto("IE", emit.ie());
        }
        if !emit.iest().is_empty() {
            self.xmlw.texto("IEST", emit.iest());
        }
        if !emit.im().is_empty() || !emit.cnae().is_empty() {
            if !emit.im().is_empty() {
                self.xmlw.texto("IM", emit.im());
            }
            if !emit.cnae().is_empty() {
                self.xmlw.texto("CNAE", emit.cnae());
            }
        }
        self.xmlw.texto("CRT", crt_to_str(emit.crt()));
        if emit.tpregimeibscbs() != TpRegimeIBSCBS::None {
            // C21a
            self.xmlw.texto(
                "tpRegimeIBSCBS",
                tp_regime_ibscbs_to_str(emit.tpregimeibscbs()),
            );
        }
        if !emit.isufemit().is_empty() {
            // C22
            self.xmlw.texto("ISUFEmit", emit.isufemit());
        }
        // C23
        self.g_identificacao_adicional(&emit.gidentificacaoadicional);
        if !emit.gcontranotapr.is_empty() {
            // C26
            self.xmlw.abrir("gContranotaPR");
            self.xmlw.texto(
                "cIndOpCN",
                c_ind_op_cn_to_str(emit.gcontranotapr.cindopcn()),
            );
            self.xmlw.fechar();
        }
        self.xmlw.fechar();
    }

    fn g_identificacao_adicional(&mut self, grupo: &GIdentificacaoAdicional) {
        // C23 / E21 - CPF ou CNPJ, verificado em validarRTC()
        if grupo.is_empty() {
            return;
        }
        self.xmlw.abrir("gIdentificacaoAdicional");
        if !grupo.cpfadicional().is_empty() {
            self.xmlw.texto("CPFAdicional", grupo.cpfadicional());
        } else {
            self.xmlw.texto("CNPJAdicional", grupo.cnpjadicional());
        }
        self.xmlw.fechar();
    }

    fn avulsa(&mut self) {
        let infnfe = self.infnfe;
        // avulsa - D01
        let avulsa = &infnfe.avulsa;
        if !avulsa.cnpj().is_empty() && !avulsa.xorgao().is_empty() {
            self.xmlw.abrir("avulsa");
            self.xmlw.texto("CNPJ", avulsa.cnpj());
            self.xmlw.texto("xOrgao", avulsa.xorgao());
            self.xmlw.texto("matr", avulsa.matr());
            self.xmlw.texto("xAgente", avulsa.xagente());
            if !avulsa.fone().is_empty() {
                self.xmlw.texto("fone", avulsa.fone());
            }
            self.xmlw.texto("UF", avulsa.uf());
            if !avulsa.ndar().is_empty() {
                self.xmlw.texto("nDAR", avulsa.ndar());
            }
            if avulsa.demi().is_some() {
                self.xmlw
                    .texto("dEmi", &data_para_str(avulsa.demi(), FormatoData::Data));
            }
            if avulsa.vdar() > 0.0 {
                self.xmlw.texto("vDAR", &decimal(avulsa.vdar(), 2));
            }
            self.xmlw.texto("repEmi", avulsa.repemi());
            if avulsa.dpag().is_some() {
                self.xmlw
                    .texto("dPag", &data_para_str(avulsa.dpag(), FormatoData::Data));
            }
            self.xmlw.fechar();
        }
    }

    fn dest(&mut self) {
        let infnfe = self.infnfe;
        // dest - E01
        let dest = &infnfe.dest;
        let ide = &infnfe.ide;
        // Quando 65 só deverá existir caso algum dos campos abaixo não esteja vazio
        if infnfe.ide.r#mod() == ModeloDF::NFCe
            && (!dest.cnpj().is_empty()
                || !dest.cpf().is_empty()
                || !dest.idestrangeiro().is_empty()
                || !dest.xnome().is_empty())
        {
            self.xmlw.abrir("dest");
            // cnpj ou cpf não os dois ou nenhum para 65
            if !dest.cnpj().is_empty() {
                self.xmlw.texto("CNPJ", dest.cnpj());
            } else if !dest.cpf().is_empty() {
                self.xmlw.texto("CPF", dest.cpf());
            } else if !dest.idestrangeiro().is_empty() {
                self.xmlw.texto("idEstrangeiro", dest.idestrangeiro());
            }
            // xNome opcional para a NFC-e->
            if !dest.xnome().is_empty() {
                if infnfe.ide.tpamb() == TpAmb::Homologacao {
                    self.xmlw.texto(
                        "xNome",
                        "NF-E EMITIDA EM AMBIENTE DE HOMOLOGACAO - SEM VALOR FISCAL",
                    );
                } else {
                    self.xmlw.texto("xNome", dest.xnome());
                }
            }
            // opcional na NFC-e; obrigatório na entrega em domicílio (indPres=4, rejeição 788)
            if !dest.enderdest.xlgr().is_empty() {
                self.ender_dest();
            }
            // No caso de NFC-e informar indIEDest=9 e não informar a tag IE;
            self.xmlw
                .texto("indIEDest", ind_ie_dest_to_str(IndIEDest::NaoContribuinte));
            if !dest.ccibobra().is_empty() {
                // E20
                self.xmlw.texto("cCIBObra", dest.ccibobra());
            }
            // E21
            self.g_identificacao_adicional(&dest.gidentificacaoadicional);
            self.xmlw.fechar();
        }
        if ide.r#mod() == ModeloDF::NFe {
            let tipo2 = ide.usa_danfe_simplificado_tipo2();
            if tipo2
                && dest.cnpj().is_empty()
                && dest.cpf().is_empty()
                && dest.idestrangeiro().is_empty()
            {
                return;
            }
            self.xmlw.abrir("dest");
            if !dest.cnpj().is_empty() {
                self.xmlw.texto("CNPJ", dest.cnpj());
            } else if !dest.cpf().is_empty() {
                self.xmlw.texto("CPF", dest.cpf());
            } else if dest.has_idestrangeiro() || infnfe.ide.iddest() == IdDest::Exterior {
                self.xmlw.texto("idEstrangeiro", dest.idestrangeiro());
            }
            if !tipo2 || !dest.xnome().is_empty() {
                if ide.tpamb() == TpAmb::Homologacao {
                    self.xmlw.texto(
                        "xNome",
                        "NF-E EMITIDA EM AMBIENTE DE HOMOLOGACAO - SEM VALOR FISCAL",
                    );
                } else {
                    self.xmlw.texto("xNome", dest.xnome());
                }
            }
            // enderDest - E05
            if !tipo2 || !dest.enderdest.xlgr().is_empty() {
                self.ender_dest();
            }
            let ind_ie_dest = if tipo2 && dest.indiedest() == IndIEDest::None {
                IndIEDest::NaoContribuinte
            } else {
                dest.indiedest()
            };
            self.xmlw
                .texto("indIEDest", ind_ie_dest_to_str(ind_ie_dest));
            if !dest.ie().is_empty() {
                self.xmlw.texto("IE", dest.ie());
            }
            if !dest.isuf().is_empty() {
                self.xmlw.texto("ISUF", dest.isuf());
            }
            if !dest.im().is_empty() {
                self.xmlw.texto("IM", dest.im());
            }
            if !dest.email().is_empty() {
                self.xmlw.texto("email", dest.email());
            }
            if !dest.ccibobra().is_empty() {
                // E20
                self.xmlw.texto("cCIBObra", dest.ccibobra());
            }
            // E21
            self.g_identificacao_adicional(&dest.gidentificacaoadicional);
            self.xmlw.fechar();
        }
    }

    fn ender_dest(&mut self) {
        let ender = &self.infnfe.dest.enderdest;
        // E05
        self.xmlw.abrir("enderDest");
        self.xmlw.texto("xLgr", ender.xlgr());
        self.xmlw.texto("nro", ender.nrotexto());
        if !ender.xcpl().is_empty() {
            self.xmlw.texto("xCpl", ender.xcpl());
        }
        self.xmlw.texto("xBairro", ender.xbairro());
        self.xmlw.texto("cMun", &ender.cmun().to_string());
        self.xmlw.texto("xMun", ender.xmun());
        self.xmlw.texto("UF", ender.uf());
        if ender.cep() > 0 {
            self.xmlw.texto("CEP", &format!("{:08}", ender.cep()));
        }
        if ender.cpais() > 0 {
            self.xmlw.texto("cPais", &ender.cpais().to_string());
        }
        if !ender.xpais().is_empty() {
            self.xmlw.texto("xPais", ender.xpais());
        }
        if !ender.fone().is_empty() {
            self.xmlw.texto("fone", ender.fone());
        }
        self.xmlw.fechar();
    }

    fn retirada(&mut self) {
        let infnfe = self.infnfe;
        // retirada - F01
        let retirada = &infnfe.retirada;
        if !retirada.cnpj().is_empty()
            || !retirada.cpf().is_empty()
            || !retirada.xnome().is_empty()
            || !retirada.xlgr().is_empty()
        {
            self.xmlw.abrir("retirada");
            // ou cnpj ou cpf não os dois
            if !retirada.cnpj().is_empty() {
                self.xmlw.texto("CNPJ", retirada.cnpj());
            } else if !retirada.cpf().is_empty() {
                self.xmlw.texto("CPF", retirada.cpf());
            } else {
                self.xmlw.texto("CNPJ", "");
            }
            if !retirada.xnome().is_empty() {
                self.xmlw.texto("xNome", retirada.xnome());
            }
            self.xmlw.texto("xLgr", retirada.xlgr());
            self.xmlw.texto("nro", retirada.nrotexto());
            if !retirada.xcpl().is_empty() {
                self.xmlw.texto("xCpl", retirada.xcpl());
            }
            self.xmlw.texto("xBairro", retirada.xbairro());
            self.xmlw.texto("cMun", &retirada.cmun().to_string());
            self.xmlw.texto("xMun", retirada.xmun());
            self.xmlw.texto("UF", retirada.uf());
            if retirada.cep() > 0 {
                self.xmlw.texto("CEP", &format!("{:08}", retirada.cep()));
            }
            if retirada.cpais() > 0 {
                self.xmlw.texto("cPais", &retirada.cpais().to_string());
            }
            if !retirada.xpais().is_empty() {
                self.xmlw.texto("xPais", retirada.xpais());
            }
            if !retirada.fone().is_empty() {
                self.xmlw.texto("fone", retirada.fone());
            }
            if !retirada.email().is_empty() {
                self.xmlw.texto("email", retirada.email());
            }
            if !retirada.ie().is_empty() {
                self.xmlw.texto("IE", retirada.ie());
            }
            self.xmlw.fechar();
        }
    }

    fn entrega(&mut self) {
        let infnfe = self.infnfe;
        // entrega - G01
        let entrega = &infnfe.entrega;
        if !entrega.cnpj().is_empty()
            || !entrega.cpf().is_empty()
            || !entrega.xnome().is_empty()
            || !entrega.xlgr().is_empty()
        {
            self.xmlw.abrir("entrega");
            // ou cnpj ou cpf não os dois
            if !entrega.cnpj().is_empty() {
                self.xmlw.texto("CNPJ", entrega.cnpj());
            } else if !entrega.cpf().is_empty() {
                self.xmlw.texto("CPF", entrega.cpf());
            } else {
                self.xmlw.texto("CNPJ", "");
            }
            if !entrega.xnome().is_empty() {
                self.xmlw.texto("xNome", entrega.xnome());
            }
            self.xmlw.texto("xLgr", entrega.xlgr());
            self.xmlw.texto("nro", entrega.nrotexto());
            if !entrega.xcpl().is_empty() {
                self.xmlw.texto("xCpl", entrega.xcpl());
            }
            self.xmlw.texto("xBairro", entrega.xbairro());
            self.xmlw.texto("cMun", &entrega.cmun().to_string());
            self.xmlw.texto("xMun", entrega.xmun());
            self.xmlw.texto("UF", entrega.uf());
            if entrega.cep() > 0 {
                self.xmlw.texto("CEP", &format!("{:08}", entrega.cep()));
            }
            if entrega.cpais() > 0 {
                self.xmlw.texto("cPais", &entrega.cpais().to_string());
            }
            if !entrega.xpais().is_empty() {
                self.xmlw.texto("xPais", entrega.xpais());
            }
            if !entrega.fone().is_empty() {
                self.xmlw.texto("fone", entrega.fone());
            }
            if !entrega.email().is_empty() {
                self.xmlw.texto("email", entrega.email());
            }
            if !entrega.ie().is_empty() {
                self.xmlw.texto("IE", entrega.ie());
            }
            self.xmlw.fechar();
        }
    }

    fn aut_xml(&mut self) {
        let infnfe = self.infnfe;
        // autXML - GA01 - container 0-10
        if infnfe.autxml.count() > 0 {
            for i in 0..infnfe.autxml.count() {
                self.xmlw.abrir("autXML");
                if !infnfe.autxml[i].cnpj().is_empty() {
                    self.xmlw.texto("CNPJ", infnfe.autxml[i].cnpj());
                } else {
                    self.xmlw.texto("CPF", infnfe.autxml[i].cpf());
                }
                self.xmlw.fechar();
            }
        }
    }

    fn det(&mut self) {
        let infnfe = self.infnfe;
        // det - H01 - container 1-990
        for i in 0..infnfe.det.count() {
            self.xmlw.abrir("det");
            self.prod(i);
            self.imposto(i);
            self.imposto_devol(i);
            if !infnfe.det[i].infadprod().is_empty() {
                self.xmlw.texto("infAdProd", infnfe.det[i].infadprod());
            }
            self.obs_item(i);
            let det = &infnfe.det[i];
            if det.vitem() > 0.0 {
                // VB01
                self.xmlw.texto("vItem", &decimal(det.vitem(), 2));
            }
            for r#ref in &det.dfereferenciado {
                // VC01 - container 0-99
                self.xmlw.abrir("DFeReferenciado");
                self.xmlw.texto("chaveAcesso", r#ref.chaveacesso());
                if r#ref.nitem() > 0 {
                    self.xmlw.texto("nItem", &r#ref.nitem().to_string());
                }
                if r#ref.indrefperda() != IndRefPerda::None {
                    // VC04
                    self.xmlw
                        .texto("indRefPerda", ind_ref_perda_to_str(r#ref.indrefperda()));
                }
                self.xmlw.fechar();
            }
            if !det.gpagantecipado.is_empty() {
                // VD01
                self.xmlw.abrir("gPagAntecipado");
                for chave in det.gpagantecipado.refnfe() {
                    // VD02
                    self.xmlw.abrir("gRefNFe");
                    self.xmlw.texto("refNFe", chave);
                    self.xmlw.fechar();
                }
                self.xmlw.fechar();
            }
            self.xmlw.fechar();
        }
        // fim for det
    }

    fn prod(&mut self, i: usize) {
        let infnfe = self.infnfe;
        let prod = &infnfe.det[i].prod;
        let veic_prod = &prod.veicprod;
        let med = &prod.med;
        let comb = &prod.comb;
        let encerrante = &comb.encerrante;
        let cide = &comb.cide;
        // nItem é um atributo da tag det, mas está dentro da classe prod
        self.xmlw.atributo("nItem", &prod.nitem().to_string());
        // prod - I01
        self.xmlw.abrir("prod");
        self.xmlw.texto("cProd", prod.cprod());
        self.xmlw.texto("cEAN", prod.cean());
        if !prod.cbarra().is_empty() {
            self.xmlw.texto("cBarra", prod.cbarra());
        }
        let ide = &infnfe.ide;
        if i == 0
            && ide.tpamb() == TpAmb::Homologacao
            && (ide.r#mod() == ModeloDF::NFCe || ide.usa_danfe_simplificado_tipo2())
        {
            self.xmlw.texto(
                "xProd",
                "NOTA FISCAL EMITIDA EM AMBIENTE DE HOMOLOGACAO - SEM VALOR FISCAL",
            );
        } else {
            self.xmlw.texto("xProd", prod.xprod());
        }
        self.xmlw.texto("NCM", prod.ncm());
        for nve in prod.listanve() {
            // I05a - 0 a 8
            self.xmlw.texto("NVE", nve);
        }
        if !prod.cest().is_empty() {
            self.xmlw.texto("CEST", prod.cest());
        }
        if prod.indescala() != IndEscala::None {
            self.xmlw
                .texto("indEscala", ind_escala_to_str(prod.indescala()));
        }
        if !prod.cnpjfab().is_empty() {
            self.xmlw.texto("CNPJFab", prod.cnpjfab());
        }
        if !prod.cbenef().is_empty() {
            self.xmlw.texto("cBenef", prod.cbenef());
        }
        for credito in &prod.gcred {
            self.xmlw.abrir("gCred");
            self.xmlw.texto("cCredPresumido", credito.ccredpresumido());
            self.xmlw
                .texto("pCredPresumido", &decimal(credito.pcredpresumido(), 4));
            self.xmlw
                .texto("vCredPresumido", &decimal(credito.vcredpresumido(), 2));
            self.xmlw.fechar();
        }
        if prod.tpcredpresibszfm() != TpCredPresIBSZFM::None {
            // I05k
            self.xmlw.texto(
                "tpCredPresIBSZFM",
                tp_cred_pres_ibs_zfm_to_str(prod.tpcredpresibszfm()),
            );
        }
        if !prod.extipi().is_empty() {
            self.xmlw.texto("EXTIPI", prod.extipi());
        }
        if !prod.ndpi().is_empty() {
            // I07
            self.xmlw.texto("nDPI", prod.ndpi());
        }
        self.xmlw.texto("CFOP", prod.cfop());
        self.xmlw.texto("uCom", prod.ucom());
        self.xmlw.texto("qCom", &decimal(prod.qcom(), 4));
        self.xmlw.texto("vUnCom", &decimal(prod.vuncom(), 10));
        self.xmlw.texto("vProd", &decimal(prod.vprod(), 2));
        if prod.has_vuncomliq() && prod.has_vprodliq() {
            // I11a
            self.xmlw.texto("vUnComLiq", &decimal(prod.vuncomliq(), 10));
            self.xmlw.texto("vProdLiq", &decimal(prod.vprodliq(), 2));
        }
        self.xmlw.texto("cEANTrib", prod.ceantrib());
        if !prod.cbarratrib().is_empty() {
            self.xmlw.texto("cBarraTrib", prod.cbarratrib());
        }
        self.xmlw.texto("uTrib", prod.utrib());
        self.xmlw.texto("qTrib", &decimal(prod.qtrib(), 4));
        self.xmlw.texto("vUnTrib", &decimal(prod.vuntrib(), 10));
        if prod.vfrete() > 0.0 {
            self.xmlw.texto("vFrete", &decimal(prod.vfrete(), 2));
        }
        if prod.vseg() > 0.0 {
            self.xmlw.texto("vSeg", &decimal(prod.vseg(), 2));
        }
        if prod.vdesc() > 0.0 {
            self.xmlw.texto("vDesc", &decimal(prod.vdesc(), 2));
        }
        if prod.voutro() > 0.0 {
            self.xmlw.texto("vOutro", &decimal(prod.voutro(), 2));
        }
        self.xmlw.texto("indTot", ind_tot_to_str(prod.indtot()));
        if prod.indbemmovelusado() != IndBemMovelUsado::None {
            // I17c
            self.xmlw.texto(
                "indBemMovelUsado",
                ind_bem_movel_usado_to_str(prod.indbemmovelusado()),
            );
        }
        if prod.cativsn() != CAtivSN::None {
            // I17d
            self.xmlw.texto("cAtivSN", c_ativ_sn_to_str(prod.cativsn()));
        }
        // DI - I18 - container 0-100
        if prod.di.count() > 0 {
            for j in 0..prod.di.count() {
                let di = &prod.di[j];
                self.xmlw.abrir("DI");
                self.xmlw.texto("nDI", di.ndi());
                self.xmlw
                    .texto("dDI", &data_para_str(di.ddi(), FormatoData::Data));
                self.xmlw.texto("xLocDesemb", di.xlocdesemb());
                self.xmlw.texto("UFDesemb", di.ufdesemb());
                self.xmlw
                    .texto("dDesemb", &data_para_str(di.ddesemb(), FormatoData::Data));
                self.xmlw
                    .texto("tpViaTransp", tp_via_transp_to_str(di.tpviatransp()));
                if di.vafrmm() > 0.0 {
                    self.xmlw.texto("vAFRMM", &decimal(di.vafrmm(), 2));
                }
                self.xmlw
                    .texto("tpIntermedio", tp_intermedio_to_str(di.tpintermedio()));
                if !di.cnpj().is_empty() {
                    self.xmlw.texto("CNPJ", di.cnpj());
                }
                if !di.cpf().is_empty() {
                    self.xmlw.texto("CPF", di.cpf());
                }
                if !di.ufterceiro().is_empty() {
                    self.xmlw.texto("UFTerceiro", di.ufterceiro());
                }
                self.xmlw.texto("cExportador", di.cexportador());
                // adi - I25 - container 1-100
                if di.adi.count() > 0 {
                    for l in 0..di.adi.count() {
                        let adi = &di.adi[l];
                        self.xmlw.abrir("adi");
                        self.xmlw.texto("nAdicao", &adi.nadicao().to_string());
                        self.xmlw.texto("nSeqAdic", &adi.nseqadic().to_string());
                        self.xmlw.texto("cFabricante", adi.cfabricante());
                        if adi.vdescdi() > 0.0 {
                            self.xmlw.texto("vDescDI", &decimal(adi.vdescdi(), 2));
                        }
                        if !adi.ndraw().is_empty() {
                            self.xmlw.texto("nDraw", adi.ndraw());
                        }
                        self.xmlw.fechar();
                    }
                }
                self.xmlw.fechar();
            }
        }
        // fim DI
        // detExport - I50 - container 0-500
        if prod.detexport.count() > 0 {
            for j in 0..prod.detexport.count() {
                let det_export = &prod.detexport[j];
                let export_ind = &det_export.exportind;
                self.xmlw.abrir("detExport");
                if !det_export.ndraw().is_empty() {
                    self.xmlw.texto("nDraw", det_export.ndraw());
                }
                // exportInd - I52
                if !export_ind.nre().is_empty()
                    || !export_ind.chnfe().is_empty()
                    || export_ind.qexport() > 0.0
                {
                    self.xmlw.abrir("exportInd");
                    self.xmlw.texto("nRE", export_ind.nre());
                    self.xmlw.texto("chNFe", export_ind.chnfe());
                    self.xmlw
                        .texto("qExport", &decimal(export_ind.qexport(), 4));
                    self.xmlw.fechar();
                }
                self.xmlw.fechar();
            }
        }
        // fim detExport
        // continuação prod
        if !prod.xped().is_empty() {
            self.xmlw.texto("xPed", prod.xped());
        }
        if prod.nitemped() > 0 {
            self.xmlw.texto("nItemPed", &prod.nitemped().to_string());
        }
        if !prod.nfci().is_empty() {
            self.xmlw.texto("nFCI", prod.nfci());
        }
        // rastro - I80 - container 0-500
        if prod.rastro.count() > 0 {
            for j in 0..prod.rastro.count() {
                let rastro = &prod.rastro[j];
                self.xmlw.abrir("rastro");
                self.xmlw.texto("nLote", rastro.nlote());
                self.xmlw.texto("qLote", &decimal(rastro.qlote(), 3));
                self.xmlw
                    .texto("dFab", &data_para_str(rastro.dfab(), FormatoData::Data));
                self.xmlw
                    .texto("dVal", &data_para_str(rastro.dval(), FormatoData::Data));
                if !rastro.cagreg().is_empty() {
                    self.xmlw.texto("cAgreg", rastro.cagreg());
                }
                self.xmlw.fechar();
            }
        }
        // SequênciaXML - I90 -x-
        // veicProd - J01
        if veic_prod.tpop() != TpOp::None {
            self.xmlw.abrir("veicProd");
            self.xmlw.texto("tpOp", tp_op_to_str(veic_prod.tpop()));
            self.xmlw.texto("chassi", veic_prod.chassi());
            self.xmlw.texto("cCor", veic_prod.ccor());
            self.xmlw.texto("xCor", veic_prod.xcor());
            self.xmlw.texto("pot", veic_prod.pot());
            self.xmlw.texto("cilin", veic_prod.cilin());
            self.xmlw.texto("pesoL", veic_prod.pesol());
            self.xmlw.texto("pesoB", veic_prod.pesob());
            self.xmlw.texto("nSerie", veic_prod.nserie());
            self.xmlw.texto("tpComb", veic_prod.tpcomb());
            self.xmlw.texto("nMotor", veic_prod.nmotor());
            self.xmlw.texto("CMT", veic_prod.cmt());
            self.xmlw.texto("dist", veic_prod.dist());
            self.xmlw.texto("anoMod", &veic_prod.anomod().to_string());
            self.xmlw.texto("anoFab", &veic_prod.anofab().to_string());
            self.xmlw.texto("tpPint", veic_prod.tppint());
            self.xmlw.texto("tpVeic", veic_prod.tpveic());
            self.xmlw.texto("espVeic", veic_prod.espveic());
            self.xmlw.texto("VIN", veic_prod.vin());
            self.xmlw
                .texto("condVeic", cond_veic_to_str(veic_prod.condveic()));
            self.xmlw.texto("cMod", veic_prod.cmod());
            self.xmlw.texto("cCorDENATRAN", veic_prod.ccordenatran());
            self.xmlw.texto("lota", &veic_prod.lota().to_string());
            self.xmlw
                .texto("tpRest", tp_rest_to_str(veic_prod.tprest()));
            self.xmlw.fechar();
        }
        // fim veicProd
        // med - K01
        if !med.cprodanvisa().is_empty() {
            self.xmlw.abrir("med");
            self.xmlw.texto("cProdANVISA", med.cprodanvisa());
            if !med.xmotivoisencao().is_empty() {
                self.xmlw.texto("xMotivoIsencao", med.xmotivoisencao());
            }
            self.xmlw.texto("vPMC", &decimal(med.vpmc(), 2));
            self.xmlw.fechar();
        }
        // arma - L01 - container 1-500
        if prod.arma.count() > 0 {
            for j in 0..prod.arma.count() {
                let arma = &prod.arma[j];
                self.xmlw.abrir("arma");
                self.xmlw.texto("tpArma", tp_arma_to_str(arma.tparma()));
                self.xmlw.texto("nSerie", arma.nserie());
                self.xmlw.texto("nCano", arma.ncano());
                self.xmlw.texto("descr", arma.descr());
                self.xmlw.fechar();
            }
        }
        // comb - LA01
        if comb.cprodanp() > 0 {
            self.xmlw.abrir("comb");
            self.xmlw.texto("cProdANP", &comb.cprodanp().to_string());
            self.xmlw.texto("descANP", comb.descanp());
            if comb.pglp() > 0.0 {
                self.xmlw.texto("pGLP", &decimal(comb.pglp(), 4));
            }
            if comb.pgnn() > 0.0 {
                self.xmlw.texto("pGNn", &decimal(comb.pgnn(), 4));
            }
            if comb.pgni() > 0.0 {
                self.xmlw.texto("pGNi", &decimal(comb.pgni(), 4));
            }
            if comb.vpart() > 0.0 {
                self.xmlw.texto("vPart", &decimal(comb.vpart(), 2));
            }
            if !comb.codif().is_empty() {
                self.xmlw.texto("CODIF", comb.codif());
            }
            if comb.qtemp() > 0.0 {
                self.xmlw.texto("qTemp", &decimal(comb.qtemp(), 4));
            }
            if !comb.ufcons().is_empty() {
                self.xmlw.texto("UFCons", comb.ufcons());
            }
            // CIDE - LA07
            if cide.vcide() > 0.0 {
                self.xmlw.abrir("CIDE");
                self.xmlw.texto("qBCProd", &decimal(cide.qbcprod(), 4));
                self.xmlw.texto("vAliqProd", &decimal(cide.valiqprod(), 4));
                self.xmlw.texto("vCIDE", &decimal(cide.vcide(), 2));
                self.xmlw.fechar();
            }
            // encerrante - LA11
            if encerrante.nbico() > 0 || encerrante.vencini() > 0.0 {
                self.xmlw.abrir("encerrante");
                self.xmlw.texto("nBico", &encerrante.nbico().to_string());
                self.xmlw.texto("nBomba", &encerrante.nbomba().to_string());
                self.xmlw
                    .texto("nTanque", &encerrante.ntanque().to_string());
                self.xmlw
                    .texto("vEncIni", &decimal(encerrante.vencini(), 3));
                self.xmlw
                    .texto("vEncFin", &decimal(encerrante.vencfin(), 3));
                self.xmlw.fechar();
            }
            // pBio - LA17 (filho de comb, independente de encerrante)
            if comb.pbio() != 0.0 {
                self.xmlw.texto("pBio", &decimal(comb.pbio(), 4));
            }
            // origComb - LA18
            if comb.origcomb.count() > 0 {
                for j in 0..comb.origcomb.count() {
                    let orig_comb = &comb.origcomb[j];
                    self.xmlw.abrir("origComb");
                    self.xmlw
                        .texto("indImport", ind_import_to_str(orig_comb.indimport()));
                    self.xmlw.texto("cUFOrig", &orig_comb.cuforig().to_string());
                    self.xmlw.texto("pOrig", &decimal(orig_comb.porig(), 4));
                    self.xmlw.fechar();
                }
            }
            self.xmlw.fechar();
        }
        // nRECOPI LB01 - pertence ao I90-> Como o I90 nao e um grupo com tag, nRECOPI fica dentro de I01-prod
        if !prod.nrecopi().is_empty() {
            self.xmlw.texto("nRECOPI", prod.nrecopi());
        }
        // identProd - LC01
        let ident_prod = &prod.identprod;
        if !ident_prod.is_empty() {
            self.xmlw.abrir("identProd");
            if ident_prod.tpidentprod() != TpIdentProd::None {
                self.xmlw.texto(
                    "tpIdentProd",
                    tp_ident_prod_to_str(ident_prod.tpidentprod()),
                );
            }
            for codigo in ident_prod.cidentprod() {
                self.xmlw.texto("cIdentProd", codigo);
            }
            if ident_prod.indautomotor() != IndAutomotor::None {
                self.xmlw.texto(
                    "indAutomotor",
                    ind_automotor_to_str(ident_prod.indautomotor()),
                );
            }
            self.xmlw.fechar();
        }
        self.xmlw.fechar();
    }

    fn imposto(&mut self, i: usize) {
        let infnfe = self.infnfe;
        // imposto - M01
        self.xmlw.abrir("imposto");
        if infnfe.det[i].imposto.vtottrib() > 0.0 {
            self.xmlw
                .texto("vTotTrib", &decimal(infnfe.det[i].imposto.vtottrib(), 2));
        }
        self.icms(i);
        self.ipi(i);
        self.ii(i);
        self.issqn(i);
        self.pis(i);
        self.pisst(i);
        self.cofins(i);
        self.cofinsst(i);
        self.icms_uf_dest(i);
        self.is(i);
        self.ibscbs(i);
        self.xmlw.fechar();
    }

    fn icms(&mut self, i: usize) {
        let infnfe = self.infnfe;
        let icms = &infnfe.det[i].imposto.icms;
        if icms.cst() != CstICMS::None || icms.csosn() != CsosnICMS::None {
            // Origem da mercadoria e igual pra todos, CST ou CSOSN
            let orig = orig_to_str(icms.orig()).to_string();
            // ICMS - N01
            self.xmlw.abrir("ICMS");
            // CST
            if icms.cst() != CstICMS::None {
                let mut cst = cst_icms_to_str(icms.cst()).to_string();
                let mut cab = String::new();
                if cst.len() == 2 {
                    cab = if cst == "41" || cst == "50" {
                        "ICMS40".to_string()
                    } else {
                        format!("{}{}", "ICMS", cst)
                    };
                } else {
                    if cst.starts_with("Part") {
                        cab = "ICMSPart".to_string();
                    } else {
                        // ST41 ou ST60
                        cab = "ICMSST".to_string();
                    }
                    cst = right(&cst, 2).to_string();
                }
                self.xmlw.abrir(&cab);
                self.xmlw.texto("orig", &orig);
                self.xmlw.texto("CST", &cst);
                // ICMS00 - N02
                if icms.cst() == CstICMS::ICMS00 {
                    self.xmlw.texto("modBC", mod_bc_to_str(icms.modbc()));
                    self.xmlw.texto("vBC", &decimal(icms.vbc(), 2));
                    self.xmlw.texto("pICMS", &decimal(icms.picms(), 4));
                    self.xmlw.texto("vICMS", &decimal(icms.vicms(), 2));
                    if icms.pfcp() > 0.0 || icms.vfcp() > 0.0 {
                        self.xmlw.texto("pFCP", &decimal(icms.pfcp(), 4));
                        self.xmlw.texto("vFCP", &decimal(icms.vfcp(), 2));
                    }
                }
                // ICMS02 - N02a
                if icms.cst() == CstICMS::ICMS02 {
                    if icms.has_qbcmono() {
                        self.xmlw.texto("qBCMono", &decimal(icms.qbcmono(), 4));
                    }
                    self.xmlw.texto("adRemICMS", &decimal(icms.adremicms(), 4));
                    self.xmlw.texto("vICMSMono", &decimal(icms.vicmsmono(), 2));
                }
                // ICMS10 - N03
                if icms.cst() == CstICMS::ICMS10 {
                    self.xmlw.texto("modBC", mod_bc_to_str(icms.modbc()));
                    self.xmlw.texto("vBC", &decimal(icms.vbc(), 2));
                    self.xmlw.texto("pICMS", &decimal(icms.picms(), 4));
                    self.xmlw.texto("vICMS", &decimal(icms.vicms(), 2));
                    if icms.vbcfcp() > 0.0 || icms.pfcp() > 0.0 || icms.vfcp() > 0.0 {
                        self.xmlw.texto("vBCFCP", &decimal(icms.vbcfcp(), 2));
                        self.xmlw.texto("pFCP", &decimal(icms.pfcp(), 4));
                        self.xmlw.texto("vFCP", &decimal(icms.vfcp(), 2));
                    }
                    self.xmlw.texto("modBCST", mod_bc_st_to_str(icms.modbcst()));
                    if icms.pmvast() > 0.0 {
                        self.xmlw.texto("pMVAST", &decimal(icms.pmvast(), 4));
                    }
                    if icms.predbcst() > 0.0 {
                        self.xmlw.texto("pRedBCST", &decimal(icms.predbcst(), 4));
                    }
                    self.xmlw.texto("vBCST", &decimal(icms.vbcst(), 2));
                    self.xmlw.texto("pICMSST", &decimal(icms.picmsst(), 4));
                    self.xmlw.texto("vICMSST", &decimal(icms.vicmsst(), 2));
                    if icms.vbcfcpst() > 0.0 || icms.pfcpst() > 0.0 || icms.vfcpst() > 0.0 {
                        self.xmlw.texto("vBCFCPST", &decimal(icms.vbcfcpst(), 2));
                        self.xmlw.texto("pFCPST", &decimal(icms.pfcpst(), 4));
                        self.xmlw.texto("vFCPST", &decimal(icms.vfcpst(), 2));
                    }
                    if icms.vicmsstdeson() > 0.0 {
                        self.xmlw
                            .texto("vICMSSTDeson", &decimal(icms.vicmsstdeson(), 2));
                        self.xmlw
                            .texto("motDesICMSST", mot_des_icms_to_str(icms.motdesicmsst()));
                    }
                }
                // ICMS15 - N03a
                if icms.cst() == CstICMS::ICMS15 {
                    if icms.has_qbcmono() {
                        self.xmlw.texto("qBCMono", &decimal(icms.qbcmono(), 4));
                    }
                    self.xmlw.texto("adRemICMS", &decimal(icms.adremicms(), 4));
                    self.xmlw.texto("vICMSMono", &decimal(icms.vicmsmono(), 2));
                    if icms.has_qbcmonoreten() {
                        self.xmlw
                            .texto("qBCMonoReten", &decimal(icms.qbcmonoreten(), 4));
                    }
                    self.xmlw
                        .texto("adRemICMSReten", &decimal(icms.adremicmsreten(), 4));
                    self.xmlw
                        .texto("vICMSMonoReten", &decimal(icms.vicmsmonoreten(), 2));
                    if icms.has_predadrem() {
                        self.xmlw.texto("pRedAdRem", &decimal(icms.predadrem(), 2));
                    }
                    if icms.motredadrem() != MotRedAdRem::None {
                        self.xmlw
                            .texto("motRedAdRem", mot_red_ad_rem_to_str(icms.motredadrem()));
                    }
                }
                // ICMS20 - N04
                if icms.cst() == CstICMS::ICMS20 {
                    self.xmlw.texto("modBC", mod_bc_to_str(icms.modbc()));
                    self.xmlw.texto("pRedBC", &decimal(icms.predbc(), 4));
                    self.xmlw.texto("vBC", &decimal(icms.vbc(), 2));
                    self.xmlw.texto("pICMS", &decimal(icms.picms(), 4));
                    self.xmlw.texto("vICMS", &decimal(icms.vicms(), 2));
                    if icms.vbcfcp() > 0.0 || icms.pfcp() > 0.0 || icms.vfcp() > 0.0 {
                        self.xmlw.texto("vBCFCP", &decimal(icms.vbcfcp(), 2));
                        self.xmlw.texto("pFCP", &decimal(icms.pfcp(), 4));
                        self.xmlw.texto("vFCP", &decimal(icms.vfcp(), 2));
                    }
                    if icms.motdesicms() != MotDesICMS::None {
                        self.xmlw
                            .texto("vICMSDeson", &decimal(icms.vicmsdeson(), 2));
                        self.xmlw
                            .texto("motDesICMS", mot_des_icms_to_str(icms.motdesicms()));
                        if icms.inddeduzdeson() != IndDeduzDeson::None {
                            self.xmlw.texto(
                                "indDeduzDeson",
                                ind_deduz_deson_to_str(icms.inddeduzdeson()),
                            );
                        }
                    }
                }
                // ICMS30 - N05
                if icms.cst() == CstICMS::ICMS30 {
                    self.xmlw.texto("modBCST", mod_bc_st_to_str(icms.modbcst()));
                    if icms.pmvast() > 0.0 {
                        self.xmlw.texto("pMVAST", &decimal(icms.pmvast(), 4));
                    }
                    if icms.predbcst() > 0.0 {
                        self.xmlw.texto("pRedBCST", &decimal(icms.predbcst(), 4));
                    }
                    self.xmlw.texto("vBCST", &decimal(icms.vbcst(), 2));
                    self.xmlw.texto("pICMSST", &decimal(icms.picmsst(), 4));
                    self.xmlw.texto("vICMSST", &decimal(icms.vicmsst(), 2));
                    if icms.vbcfcpst() > 0.0 || icms.pfcpst() > 0.0 || icms.vfcpst() > 0.0 {
                        self.xmlw.texto("vBCFCPST", &decimal(icms.vbcfcpst(), 2));
                        self.xmlw.texto("pFCPST", &decimal(icms.pfcpst(), 4));
                        self.xmlw.texto("vFCPST", &decimal(icms.vfcpst(), 2));
                    }
                    if icms.motdesicms() != MotDesICMS::None {
                        self.xmlw
                            .texto("vICMSDeson", &decimal(icms.vicmsdeson(), 2));
                        self.xmlw
                            .texto("motDesICMS", mot_des_icms_to_str(icms.motdesicms()));
                        if icms.inddeduzdeson() != IndDeduzDeson::None {
                            self.xmlw.texto(
                                "indDeduzDeson",
                                ind_deduz_deson_to_str(icms.inddeduzdeson()),
                            );
                        }
                    }
                }
                // ICMS40 - N06 - ICMS= 40, 41, 50
                if icms.cst() == CstICMS::ICMS40
                    || icms.cst() == CstICMS::ICMS41
                    || icms.cst() == CstICMS::ICMS50
                {
                    // ICMS=40, 41, 50
                    if icms.motdesicms() != MotDesICMS::None {
                        self.xmlw
                            .texto("vICMSDeson", &decimal(icms.vicmsdeson(), 2));
                        self.xmlw
                            .texto("motDesICMS", mot_des_icms_to_str(icms.motdesicms()));
                        if icms.inddeduzdeson() != IndDeduzDeson::None {
                            self.xmlw.texto(
                                "indDeduzDeson",
                                ind_deduz_deson_to_str(icms.inddeduzdeson()),
                            );
                        }
                    }
                }
                // ICMS51 - N07
                if icms.cst() == CstICMS::ICMS51 {
                    if icms.modbc() != ModBC::None {
                        self.xmlw.texto("modBC", mod_bc_to_str(icms.modbc()));
                    }
                    if icms.has_predbc() {
                        self.xmlw.texto("pRedBC", &decimal(icms.predbc(), 4));
                    }
                    if !icms.cbenefrbc().is_empty() {
                        self.xmlw.texto("cBenefRBC", icms.cbenefrbc());
                    }
                    if icms.has_vbc() {
                        self.xmlw.texto("vBC", &decimal(icms.vbc(), 2));
                    }
                    if icms.has_picms() {
                        self.xmlw.texto("pICMS", &decimal(icms.picms(), 4));
                    }
                    if icms.has_vicmsop() {
                        self.xmlw.texto("vICMSOp", &decimal(icms.vicmsop(), 2));
                    }
                    if icms.has_pdif() {
                        self.xmlw.texto("pDif", &decimal(icms.pdif(), 4));
                    }
                    if icms.has_vicmsdif() {
                        self.xmlw.texto("vICMSDif", &decimal(icms.vicmsdif(), 2));
                    }
                    if icms.has_vicms() {
                        self.xmlw.texto("vICMS", &decimal(icms.vicms(), 2));
                    }
                    if icms.vbcfcp() > 0.0 || icms.pfcp() > 0.0 || icms.vfcp() > 0.0 {
                        self.xmlw.texto("vBCFCP", &decimal(icms.vbcfcp(), 2));
                        self.xmlw.texto("pFCP", &decimal(icms.pfcp(), 4));
                        self.xmlw.texto("vFCP", &decimal(icms.vfcp(), 2));
                    }
                    if icms.pfcpdif() > 0.0 || icms.vfcpdif() > 0.0 {
                        self.xmlw.texto("pFCPDif", &decimal(icms.pfcpdif(), 4));
                        self.xmlw.texto("vFCPDif", &decimal(icms.vfcpdif(), 2));
                    }
                    if icms.vfcpefet() > 0.0 {
                        self.xmlw.texto("vFCPEfet", &decimal(icms.vfcpefet(), 2));
                    }
                }
                // ICMS53 - N07a
                if icms.cst() == CstICMS::ICMS53 {
                    if icms.has_qbcmono() {
                        self.xmlw.texto("qBCMono", &decimal(icms.qbcmono(), 4));
                    }
                    if icms.has_adremicms() {
                        self.xmlw.texto("adRemICMS", &decimal(icms.adremicms(), 4));
                    }
                    if icms.has_vicmsmonoop() {
                        self.xmlw
                            .texto("vICMSMonoOp", &decimal(icms.vicmsmonoop(), 2));
                    }
                    if icms.has_pdif() {
                        self.xmlw.texto("pDif", &decimal(icms.pdif(), 4));
                    }
                    if icms.has_vicmsmonodif() {
                        self.xmlw
                            .texto("vICMSMonoDif", &decimal(icms.vicmsmonodif(), 2));
                    }
                    if icms.has_vicmsmono() {
                        self.xmlw.texto("vICMSMono", &decimal(icms.vicmsmono(), 2));
                    }
                }
                // ICMS60 - N08
                if icms.cst() == CstICMS::ICMS60 {
                    // Regras N12-81 e N12a-50 da NT 2018.005 para o modelo 55.
                    let emitir_icms_st_ret = infnfe.ide.r#mod() == ModeloDF::NFe
                        && infnfe.ide.indfinal() == IndFinal::Normal;
                    if emitir_icms_st_ret
                        || icms.has_icmsstret()
                        || icms.has_pst()
                        || icms.has_vicmssubstituto()
                    {
                        self.xmlw.texto("vBCSTRet", &decimal(icms.vbcstret(), 2));
                        self.xmlw.texto("pST", &decimal(icms.pst(), 4));
                        if emitir_icms_st_ret || icms.has_vicmssubstituto() {
                            self.xmlw
                                .texto("vICMSSubstituto", &decimal(icms.vicmssubstituto(), 2));
                        }
                        self.xmlw
                            .texto("vICMSSTRet", &decimal(icms.vicmsstret(), 2));
                    }
                    if icms.has_fcpstret() {
                        self.xmlw
                            .texto("vBCFCPSTRet", &decimal(icms.vbcfcpstret(), 2));
                        self.xmlw.texto("pFCPSTRet", &decimal(icms.pfcpstret(), 4));
                        self.xmlw.texto("vFCPSTRet", &decimal(icms.vfcpstret(), 2));
                    }
                    if icms.has_icmsefet() {
                        self.xmlw
                            .texto("pRedBCEfet", &decimal(icms.predbcefet(), 4));
                        self.xmlw.texto("vBCEfet", &decimal(icms.vbcefet(), 2));
                        self.xmlw.texto("pICMSEfet", &decimal(icms.picmsefet(), 4));
                        self.xmlw.texto("vICMSEfet", &decimal(icms.vicmsefet(), 2));
                    }
                }
                // ICMS61 - N08a
                if icms.cst() == CstICMS::ICMS61 {
                    if icms.has_qbcmonoret() {
                        self.xmlw
                            .texto("qBCMonoRet", &decimal(icms.qbcmonoret(), 4));
                    }
                    self.xmlw
                        .texto("adRemICMSRet", &decimal(icms.adremicmsret(), 4));
                    self.xmlw
                        .texto("vICMSMonoRet", &decimal(icms.vicmsmonoret(), 2));
                }
                // ICMSPart - N10a
                if icms.cst() == CstICMS::ICMSPart10
                    || icms.cst() == CstICMS::ICMSPart20
                    || icms.cst() == CstICMS::ICMSPart90
                {
                    self.xmlw.texto("modBC", mod_bc_to_str(icms.modbc()));
                    self.xmlw.texto("vBC", &decimal(icms.vbc(), 2));
                    if icms.predbc() > 0.0 {
                        self.xmlw.texto("pRedBC", &decimal(icms.predbc(), 4));
                    }
                    self.xmlw.texto("pICMS", &decimal(icms.picms(), 4));
                    self.xmlw.texto("vICMS", &decimal(icms.vicms(), 2));
                    self.xmlw.texto("modBCST", mod_bc_st_to_str(icms.modbcst()));
                    if icms.pmvast() > 0.0 {
                        self.xmlw.texto("pMVAST", &decimal(icms.pmvast(), 4));
                    }
                    if icms.predbcst() > 0.0 {
                        self.xmlw.texto("pRedBCST", &decimal(icms.predbcst(), 4));
                    }
                    self.xmlw.texto("vBCST", &decimal(icms.vbcst(), 2));
                    self.xmlw.texto("pICMSST", &decimal(icms.picmsst(), 4));
                    self.xmlw.texto("vICMSST", &decimal(icms.vicmsst(), 2));
                    if icms.vbcfcpst() > 0.0 || icms.pfcpst() > 0.0 || icms.vfcpst() > 0.0 {
                        self.xmlw.texto("vBCFCPST", &decimal(icms.vbcfcpst(), 2));
                        self.xmlw.texto("pFCPST", &decimal(icms.pfcpst(), 4));
                        self.xmlw.texto("vFCPST", &decimal(icms.vfcpst(), 2));
                    }
                    self.xmlw.texto("pBCOp", &decimal(icms.pbcop(), 4));
                    self.xmlw.texto("UFST", icms.ufst());
                    if icms.motdesicms() != MotDesICMS::None {
                        self.xmlw
                            .texto("vICMSDeson", &decimal(icms.vicmsdeson(), 2));
                        self.xmlw
                            .texto("motDesICMS", mot_des_icms_to_str(icms.motdesicms()));
                        if icms.inddeduzdeson() != IndDeduzDeson::None {
                            self.xmlw.texto(
                                "indDeduzDeson",
                                ind_deduz_deson_to_str(icms.inddeduzdeson()),
                            );
                        }
                    }
                }
                // ICMS70 - N09
                if icms.cst() == CstICMS::ICMS70 {
                    self.xmlw.texto("modBC", mod_bc_to_str(icms.modbc()));
                    self.xmlw.texto("pRedBC", &decimal(icms.predbc(), 4));
                    self.xmlw.texto("vBC", &decimal(icms.vbc(), 2));
                    self.xmlw.texto("pICMS", &decimal(icms.picms(), 4));
                    self.xmlw.texto("vICMS", &decimal(icms.vicms(), 2));
                    if icms.vbcfcp() > 0.0 || icms.pfcp() > 0.0 || icms.vfcp() > 0.0 {
                        self.xmlw.texto("vBCFCP", &decimal(icms.vbcfcp(), 2));
                        self.xmlw.texto("pFCP", &decimal(icms.pfcp(), 4));
                        self.xmlw.texto("vFCP", &decimal(icms.vfcp(), 2));
                    }
                    self.xmlw.texto("modBCST", mod_bc_st_to_str(icms.modbcst()));
                    if icms.pmvast() > 0.0 {
                        self.xmlw.texto("pMVAST", &decimal(icms.pmvast(), 4));
                    }
                    if icms.predbcst() > 0.0 {
                        self.xmlw.texto("pRedBCST", &decimal(icms.predbcst(), 4));
                    }
                    self.xmlw.texto("vBCST", &decimal(icms.vbcst(), 2));
                    self.xmlw.texto("pICMSST", &decimal(icms.picmsst(), 4));
                    self.xmlw.texto("vICMSST", &decimal(icms.vicmsst(), 2));
                    if icms.vbcfcpst() > 0.0 || icms.pfcpst() > 0.0 || icms.vfcpst() > 0.0 {
                        self.xmlw.texto("vBCFCPST", &decimal(icms.vbcfcpst(), 2));
                        self.xmlw.texto("pFCPST", &decimal(icms.pfcpst(), 4));
                        self.xmlw.texto("vFCPST", &decimal(icms.vfcpst(), 2));
                    }
                    if icms.motdesicms() != MotDesICMS::None {
                        self.xmlw
                            .texto("vICMSDeson", &decimal(icms.vicmsdeson(), 2));
                        self.xmlw
                            .texto("motDesICMS", mot_des_icms_to_str(icms.motdesicms()));
                        if icms.inddeduzdeson() != IndDeduzDeson::None {
                            self.xmlw.texto(
                                "indDeduzDeson",
                                ind_deduz_deson_to_str(icms.inddeduzdeson()),
                            );
                        }
                    }
                    if icms.vicmsstdeson() > 0.0 {
                        self.xmlw
                            .texto("vICMSSTDeson", &decimal(icms.vicmsstdeson(), 2));
                        self.xmlw
                            .texto("motDesICMSST", mot_des_icms_to_str(icms.motdesicmsst()));
                    }
                }
                // ICMS90 - N10
                if icms.cst() == CstICMS::ICMS90 {
                    let diferimento = icms.has_vicmsop() || icms.has_pdif() || icms.has_vicmsdif();
                    let fcp = icms.vbcfcp() > 0.0 || icms.pfcp() > 0.0 || icms.vfcp() > 0.0;
                    let diferimento_fcp = icms.has_fcpdif();
                    if icms.modbc() != ModBC::None
                        || icms.vbc() > 0.0
                        || icms.predbc() > 0.0
                        || !icms.cbenefrbc().is_empty()
                        || icms.picms() > 0.0
                        || icms.vicms() > 0.0
                        || diferimento
                        || fcp
                        || diferimento_fcp
                    {
                        self.xmlw.texto("modBC", mod_bc_to_str(icms.modbc()));
                        self.xmlw.texto("vBC", &decimal(icms.vbc(), 2));
                        if icms.predbc() > 0.0 {
                            self.xmlw.texto("pRedBC", &decimal(icms.predbc(), 4));
                        }
                        if !icms.cbenefrbc().is_empty() {
                            self.xmlw.texto("cBenefRBC", icms.cbenefrbc());
                        }
                        self.xmlw.texto("pICMS", &decimal(icms.picms(), 4));
                        if diferimento {
                            self.xmlw.texto("vICMSOp", &decimal(icms.vicmsop(), 2));
                            self.xmlw.texto("pDif", &decimal(icms.pdif(), 4));
                            self.xmlw.texto("vICMSDif", &decimal(icms.vicmsdif(), 2));
                        }
                        self.xmlw.texto("vICMS", &decimal(icms.vicms(), 2));
                        if fcp {
                            self.xmlw.texto("vBCFCP", &decimal(icms.vbcfcp(), 2));
                            self.xmlw.texto("pFCP", &decimal(icms.pfcp(), 4));
                            self.xmlw.texto("vFCP", &decimal(icms.vfcp(), 2));
                        }
                        if diferimento_fcp {
                            self.xmlw.texto("pFCPDif", &decimal(icms.pfcpdif(), 4));
                            self.xmlw.texto("vFCPDif", &decimal(icms.vfcpdif(), 2));
                            if icms.has_vfcpefet() {
                                self.xmlw.texto("vFCPEfet", &decimal(icms.vfcpefet(), 2));
                            }
                        }
                    }
                    let fcp_st =
                        icms.vbcfcpst() > 0.0 || icms.pfcpst() > 0.0 || icms.vfcpst() > 0.0;
                    if icms.modbcst() != ModBCST::None
                        || icms.pmvast() > 0.0
                        || icms.predbcst() > 0.0
                        || icms.vbcst() > 0.0
                        || icms.picmsst() > 0.0
                        || icms.vicmsst() != 0.0
                        || fcp_st
                    {
                        self.xmlw.texto("modBCST", mod_bc_st_to_str(icms.modbcst()));
                        if icms.pmvast() > 0.0 {
                            self.xmlw.texto("pMVAST", &decimal(icms.pmvast(), 4));
                        }
                        if icms.predbcst() > 0.0 {
                            self.xmlw.texto("pRedBCST", &decimal(icms.predbcst(), 4));
                        }
                        self.xmlw.texto("vBCST", &decimal(icms.vbcst(), 2));
                        self.xmlw.texto("pICMSST", &decimal(icms.picmsst(), 4));
                        self.xmlw.texto("vICMSST", &decimal(icms.vicmsst(), 2));
                        if fcp_st {
                            self.xmlw.texto("vBCFCPST", &decimal(icms.vbcfcpst(), 2));
                            self.xmlw.texto("pFCPST", &decimal(icms.pfcpst(), 4));
                            self.xmlw.texto("vFCPST", &decimal(icms.vfcpst(), 2));
                        }
                    }
                    if icms.motdesicms() != MotDesICMS::None {
                        self.xmlw
                            .texto("vICMSDeson", &decimal(icms.vicmsdeson(), 2));
                        self.xmlw
                            .texto("motDesICMS", mot_des_icms_to_str(icms.motdesicms()));
                        if icms.inddeduzdeson() != IndDeduzDeson::None {
                            self.xmlw.texto(
                                "indDeduzDeson",
                                ind_deduz_deson_to_str(icms.inddeduzdeson()),
                            );
                        }
                    }
                    if icms.motdesicmsst() != MotDesICMS::None || icms.vicmsstdeson() > 0.0 {
                        self.xmlw
                            .texto("vICMSSTDeson", &decimal(icms.vicmsstdeson(), 2));
                        self.xmlw
                            .texto("motDesICMSST", mot_des_icms_to_str(icms.motdesicmsst()));
                    }
                }
                // ICMSST - N10b
                if icms.cst() == CstICMS::ICMSST41 || icms.cst() == CstICMS::ICMSST60 {
                    self.xmlw.texto("vBCSTRet", &decimal(icms.vbcstret(), 2));
                    let emitir_icms_st_ret = icms.cst() == CstICMS::ICMSST60
                        && infnfe.ide.r#mod() == ModeloDF::NFe
                        && infnfe.ide.indfinal() == IndFinal::Normal;
                    if emitir_icms_st_ret || icms.has_pst() {
                        self.xmlw.texto("pST", &decimal(icms.pst(), 4));
                    }
                    if emitir_icms_st_ret || icms.has_vicmssubstituto() {
                        self.xmlw
                            .texto("vICMSSubstituto", &decimal(icms.vicmssubstituto(), 2));
                    }
                    self.xmlw
                        .texto("vICMSSTRet", &decimal(icms.vicmsstret(), 2));
                    if icms.has_fcpstret() {
                        self.xmlw
                            .texto("vBCFCPSTRet", &decimal(icms.vbcfcpstret(), 2));
                        self.xmlw.texto("pFCPSTRet", &decimal(icms.pfcpstret(), 4));
                        self.xmlw.texto("vFCPSTRet", &decimal(icms.vfcpstret(), 2));
                    }
                    self.xmlw.texto("vBCSTDest", &decimal(icms.vbcstdest(), 2));
                    self.xmlw
                        .texto("vICMSSTDest", &decimal(icms.vicmsstdest(), 2));
                    if icms.has_icmsefet() {
                        self.xmlw
                            .texto("pRedBCEfet", &decimal(icms.predbcefet(), 4));
                        self.xmlw.texto("vBCEfet", &decimal(icms.vbcefet(), 2));
                        self.xmlw.texto("pICMSEfet", &decimal(icms.picmsefet(), 4));
                        self.xmlw.texto("vICMSEfet", &decimal(icms.vicmsefet(), 2));
                    }
                }
                self.xmlw.fechar();
            } else {
                // CSOSN - Simples Nacional, incluindo CRT=4 (MEI)
                let csosn = csosn_icms_to_str(icms.csosn()).to_string();
                let mut cab = format!("{}{}", "ICMSSN", csosn);
                if icms.csosn() == CsosnICMS::ICMSSN103
                    || icms.csosn() == CsosnICMS::ICMSSN300
                    || icms.csosn() == CsosnICMS::ICMSSN400
                {
                    cab = "ICMSSN102".to_string();
                } else if icms.csosn() == CsosnICMS::ICMSSN203 {
                    cab = "ICMSSN202".to_string();
                }
                self.xmlw.abrir(&cab);
                // O XSD só permite omitir a origem em ICMSSN102 e ICMSSN900. A RV N11-10 a dispensa
                // para MEI (NT 2024.001) e nas notas de crédito e de débito (NT 2025.002 v1.61).
                let fin_nfe = infnfe.ide.finnfe();
                let origem_opcional = (cab == "ICMSSN102" || cab == "ICMSSN900")
                    && (infnfe.emit.crt() == Crt::SimplesMEI
                        || fin_nfe == FinNFe::NotaCredito
                        || fin_nfe == FinNFe::NotaDebito);
                if !origem_opcional || icms.orig() != Orig::None {
                    self.xmlw.texto("orig", &orig);
                }
                self.xmlw.texto("CSOSN", &csosn);
                // CSOSN=101
                if icms.csosn() == CsosnICMS::ICMSSN101 {
                    self.xmlw.texto("pCredSN", &decimal(icms.pcredsn(), 4));
                    self.xmlw
                        .texto("vCredICMSSN", &decimal(icms.vcredicmssn(), 2));
                }
                // CSON 102, 103, 300 ou 400
                if icms.csosn() == CsosnICMS::ICMSSN102
                    || icms.csosn() == CsosnICMS::ICMSSN103
                    || icms.csosn() == CsosnICMS::ICMSSN300
                    || icms.csosn() == CsosnICMS::ICMSSN400
                {
                    // não ha nada ate o momento
                }
                // CSON 201
                if icms.csosn() == CsosnICMS::ICMSSN201 {
                    self.xmlw.texto("modBCST", mod_bc_st_to_str(icms.modbcst()));
                    if icms.pmvast() > 0.0 {
                        self.xmlw.texto("pMVAST", &decimal(icms.pmvast(), 4));
                    }
                    if icms.predbcst() > 0.0 {
                        self.xmlw.texto("pRedBCST", &decimal(icms.predbcst(), 4));
                    }
                    self.xmlw.texto("vBCST", &decimal(icms.vbcst(), 2));
                    self.xmlw.texto("pICMSST", &decimal(icms.picmsst(), 4));
                    self.xmlw.texto("vICMSST", &decimal(icms.vicmsst(), 2));
                    if icms.vbcfcpst() > 0.0
                        || icms.pfcpst() > 0.0
                        || icms.vfcpst() > 0.0
                        || icms.pcredsn() > 0.0
                        || icms.vcredicmssn() > 0.0
                    {
                        self.xmlw.texto("vBCFCPST", &decimal(icms.vbcfcpst(), 2));
                        self.xmlw.texto("pFCPST", &decimal(icms.pfcpst(), 4));
                        self.xmlw.texto("vFCPST", &decimal(icms.vfcpst(), 2));
                        self.xmlw.texto("pCredSN", &decimal(icms.pcredsn(), 4));
                        self.xmlw
                            .texto("vCredICMSSN", &decimal(icms.vcredicmssn(), 2));
                    }
                }
                // CSON 202 ou 203
                if icms.csosn() == CsosnICMS::ICMSSN202 || icms.csosn() == CsosnICMS::ICMSSN203 {
                    self.xmlw.texto("modBCST", mod_bc_st_to_str(icms.modbcst()));
                    if icms.pmvast() > 0.0 {
                        self.xmlw.texto("pMVAST", &decimal(icms.pmvast(), 4));
                    }
                    if icms.predbcst() > 0.0 {
                        self.xmlw.texto("pRedBCST", &decimal(icms.predbcst(), 4));
                    }
                    self.xmlw.texto("vBCST", &decimal(icms.vbcst(), 2));
                    self.xmlw.texto("pICMSST", &decimal(icms.picmsst(), 4));
                    self.xmlw.texto("vICMSST", &decimal(icms.vicmsst(), 2));
                    if icms.vbcfcpst() > 0.0 || icms.pfcpst() > 0.0 || icms.vfcpst() > 0.0 {
                        self.xmlw.texto("vBCFCPST", &decimal(icms.vbcfcpst(), 2));
                        self.xmlw.texto("pFCPST", &decimal(icms.pfcpst(), 4));
                        self.xmlw.texto("vFCPST", &decimal(icms.vfcpst(), 2));
                    }
                }
                // CSON 500
                if icms.csosn() == CsosnICMS::ICMSSN500 {
                    // Regras N12-81 e N12a-50 da NT 2018.005 para o modelo 55.
                    let emitir_icms_st_ret = infnfe.ide.r#mod() == ModeloDF::NFe
                        && infnfe.ide.indfinal() == IndFinal::Normal;
                    if emitir_icms_st_ret
                        || icms.has_icmsstret()
                        || icms.has_pst()
                        || icms.has_vicmssubstituto()
                    {
                        self.xmlw.texto("vBCSTRet", &decimal(icms.vbcstret(), 2));
                        self.xmlw.texto("pST", &decimal(icms.pst(), 4));
                        if emitir_icms_st_ret || icms.has_vicmssubstituto() {
                            self.xmlw
                                .texto("vICMSSubstituto", &decimal(icms.vicmssubstituto(), 2));
                        }
                        self.xmlw
                            .texto("vICMSSTRet", &decimal(icms.vicmsstret(), 2));
                    }
                    if icms.has_fcpstret() {
                        self.xmlw
                            .texto("vBCFCPSTRet", &decimal(icms.vbcfcpstret(), 2));
                        self.xmlw.texto("pFCPSTRet", &decimal(icms.pfcpstret(), 4));
                        self.xmlw.texto("vFCPSTRet", &decimal(icms.vfcpstret(), 2));
                    }
                    if icms.has_icmsefet() {
                        self.xmlw
                            .texto("pRedBCEfet", &decimal(icms.predbcefet(), 4));
                        self.xmlw.texto("vBCEfet", &decimal(icms.vbcefet(), 2));
                        self.xmlw.texto("pICMSEfet", &decimal(icms.picmsefet(), 4));
                        self.xmlw.texto("vICMSEfet", &decimal(icms.vicmsefet(), 2));
                    }
                }
                // CSON 900
                if icms.csosn() == CsosnICMS::ICMSSN900 {
                    // ICMS próprio: grupo opcional no XSD, gerado somente se informado
                    if icms.modbc() != ModBC::None
                        || icms.vbc() > 0.0
                        || icms.predbc() > 0.0
                        || icms.picms() > 0.0
                        || icms.vicms() > 0.0
                    {
                        self.xmlw.texto("modBC", mod_bc_to_str(icms.modbc()));
                        self.xmlw.texto("vBC", &decimal(icms.vbc(), 2));
                        if icms.predbc() > 0.0 {
                            self.xmlw.texto("pRedBC", &decimal(icms.predbc(), 4));
                        }
                        self.xmlw.texto("pICMS", &decimal(icms.picms(), 4));
                        self.xmlw.texto("vICMS", &decimal(icms.vicms(), 2));
                    }
                    if icms.modbcst() != ModBCST::None
                        || icms.vbcst() > 0.0
                        || icms.picmsst() > 0.0
                        || icms.vicmsst() > 0.0
                    {
                        self.xmlw.texto("modBCST", mod_bc_st_to_str(icms.modbcst()));
                        if icms.pmvast() > 0.0 {
                            self.xmlw.texto("pMVAST", &decimal(icms.pmvast(), 4));
                        }
                        if icms.predbcst() > 0.0 {
                            self.xmlw.texto("pRedBCST", &decimal(icms.predbcst(), 4));
                        }
                        self.xmlw.texto("vBCST", &decimal(icms.vbcst(), 2));
                        self.xmlw.texto("pICMSST", &decimal(icms.picmsst(), 4));
                        self.xmlw.texto("vICMSST", &decimal(icms.vicmsst(), 2));
                    }
                    if icms.vbcfcpst() > 0.0 || icms.pfcpst() > 0.0 || icms.vfcpst() > 0.0 {
                        self.xmlw.texto("vBCFCPST", &decimal(icms.vbcfcpst(), 2));
                        self.xmlw.texto("pFCPST", &decimal(icms.pfcpst(), 4));
                        self.xmlw.texto("vFCPST", &decimal(icms.vfcpst(), 2));
                    }
                    if icms.pcredsn() > 0.0 || icms.vcredicmssn() > 0.0 {
                        self.xmlw.texto("pCredSN", &decimal(icms.pcredsn(), 4));
                        self.xmlw
                            .texto("vCredICMSSN", &decimal(icms.vcredicmssn(), 2));
                    }
                }
                self.xmlw.fechar();
            }
            self.xmlw.fechar();
        } else if icms.has_vicmsprevisto() {
            self.xmlw.abrir("ICMS");
            // NB01
            self.xmlw.abrir("ICMSPrevistoPagtoAntecip");
            self.xmlw
                .texto("vICMSPrevisto", &decimal(icms.vicmsprevisto(), 2));
            self.xmlw.fechar();
            self.xmlw.fechar();
        }
    }

    fn icms_uf_dest(&mut self, i: usize) {
        let infnfe = self.infnfe;
        // ICMSUFDest - NA01
        let icms_uf_dest = &infnfe.det[i].imposto.icmsufdest;
        if icms_uf_dest.vbcufdest() > 0.0
            || icms_uf_dest.vbcfcpufdest() > 0.0
            || icms_uf_dest.picmsufdest() > 0.0
            || icms_uf_dest.picmsinter() > 0.0
            || icms_uf_dest.picmsinterpart() > 0.0
            || icms_uf_dest.vicmsufdest() > 0.0
            || icms_uf_dest.vicmsufremet() > 0.0
        {
            self.xmlw.abrir("ICMSUFDest");
            self.xmlw
                .texto("vBCUFDest", &decimal(icms_uf_dest.vbcufdest(), 2));
            self.xmlw
                .texto("vBCFCPUFDest", &decimal(icms_uf_dest.vbcfcpufdest(), 2));
            if icms_uf_dest.pfcpufdest() > 0.0 {
                self.xmlw
                    .texto("pFCPUFDest", &decimal(icms_uf_dest.pfcpufdest(), 4));
            }
            self.xmlw
                .texto("pICMSUFDest", &decimal(icms_uf_dest.picmsufdest(), 4));
            self.xmlw
                .texto("pICMSInter", &decimal(icms_uf_dest.picmsinter(), 2));
            self.xmlw
                .texto("pICMSInterPart", &decimal(icms_uf_dest.picmsinterpart(), 4));
            if icms_uf_dest.vfcpufdest() > 0.0 {
                self.xmlw
                    .texto("vFCPUFDest", &decimal(icms_uf_dest.vfcpufdest(), 2));
            }
            self.xmlw
                .texto("vICMSUFDest", &decimal(icms_uf_dest.vicmsufdest(), 2));
            self.xmlw
                .texto("vICMSUFRemet", &decimal(icms_uf_dest.vicmsufremet(), 2));
            self.xmlw.fechar();
        }
    }

    fn ipi(&mut self, i: usize) {
        let infnfe = self.infnfe;
        // IPI - O01
        let ipi = &infnfe.det[i].imposto.ipi;
        if ipi.cst() != CstIPI::None
            || !ipi.cnpjprod().is_empty()
            || !ipi.cselo().is_empty()
            || ipi.qselo() > 0
            || !ipi.cenq().is_empty()
        {
            self.xmlw.abrir("IPI");
            if !ipi.cnpjprod().is_empty() {
                self.xmlw.texto("CNPJProd", ipi.cnpjprod());
            }
            if !ipi.cselo().is_empty() {
                self.xmlw.texto("cSelo", ipi.cselo());
            }
            if ipi.qselo() > 0 {
                self.xmlw.texto("qSelo", &ipi.qselo().to_string());
            }
            self.xmlw.texto("cEnq", ipi.cenq());
            // IPITrib - O07
            if ipi.cst() == CstIPI::IPI00
                || ipi.cst() == CstIPI::IPI49
                || ipi.cst() == CstIPI::IPI50
                || ipi.cst() == CstIPI::IPI99
            {
                self.xmlw.abrir("IPITrib");
                self.xmlw.texto("CST", cst_ipi_to_str(ipi.cst()));
                // Informar os campos O10 e O13 se o cálculo do IPI for por alíquota.
                if ipi.vbc() > 0.0 || ipi.pipi() > 0.0 {
                    self.xmlw.texto("vBC", &decimal(ipi.vbc(), 2));
                    self.xmlw.texto("pIPI", &decimal(ipi.pipi(), 4));
                }
                // Informar os campos O11 e O12 se o cálculo do IPI for de valor por unidade.
                if ipi.qunid() > 0.0 || ipi.vunid() > 0.0 {
                    self.xmlw.texto("qUnid", &decimal(ipi.qunid(), 4));
                    self.xmlw.texto("vUnid", &decimal(ipi.vunid(), 4));
                }
                self.xmlw.texto("vIPI", &decimal(ipi.vipi(), 2));
                self.xmlw.fechar();
            }
            // IPINT - O08
            if ipi.cst() == CstIPI::IPI01
                || ipi.cst() == CstIPI::IPI02
                || ipi.cst() == CstIPI::IPI03
                || ipi.cst() == CstIPI::IPI04
                || ipi.cst() == CstIPI::IPI05
                || ipi.cst() == CstIPI::IPI51
                || ipi.cst() == CstIPI::IPI52
                || ipi.cst() == CstIPI::IPI53
                || ipi.cst() == CstIPI::IPI54
                || ipi.cst() == CstIPI::IPI55
            {
                self.xmlw.abrir("IPINT");
                self.xmlw.texto("CST", cst_ipi_to_str(ipi.cst()));
                self.xmlw.fechar();
            }
            self.xmlw.fechar();
        }
    }

    fn ii(&mut self, i: usize) {
        let infnfe = self.infnfe;
        // II - P01
        let ii = &infnfe.det[i].imposto.ii;
        // para condição so o vBC basta ja que todos são obrigatorios, caso queira exibir o grupo
        if ii.vbc() > 0.0 {
            self.xmlw.abrir("II");
            self.xmlw.texto("vBC", &decimal(ii.vbc(), 2));
            self.xmlw.texto("vDespAdu", &decimal(ii.vdespadu(), 2));
            self.xmlw.texto("vII", &decimal(ii.vii(), 2));
            self.xmlw.texto("vIOF", &decimal(ii.viof(), 2));
            self.xmlw.fechar();
        }
    }

    fn pis(&mut self, i: usize) {
        let infnfe = self.infnfe;
        // PIS - Q01
        let pis = &infnfe.det[i].imposto.pis;
        // so o CST basta ja que e obrigatorio
        if pis.cst() != CstPIS::None {
            self.xmlw.abrir("PIS");
            // PISAliq - Q02
            if pis.cst() == CstPIS::PIS01 || pis.cst() == CstPIS::PIS02 {
                self.xmlw.abrir("PISAliq");
                self.xmlw.texto("CST", cst_pis_to_str(pis.cst()));
                self.xmlw.texto("vBC", &decimal(pis.vbc(), 2));
                self.xmlw.texto("pPIS", &decimal(pis.ppis(), 4));
                self.xmlw.texto("vPIS", &decimal(pis.vpis(), 2));
                self.xmlw.fechar();
            }
            // PISQtde - Q03
            if pis.cst() == CstPIS::PIS03 {
                self.xmlw.abrir("PISQtde");
                self.xmlw.texto("CST", cst_pis_to_str(pis.cst()));
                self.xmlw.texto("qBCProd", &decimal(pis.qbcprod(), 4));
                self.xmlw.texto("vAliqProd", &decimal(pis.valiqprod(), 4));
                self.xmlw.texto("vPIS", &decimal(pis.vpis(), 2));
                self.xmlw.fechar();
            }
            // PISNT - Q04
            if pis.cst() == CstPIS::PIS04
                || pis.cst() == CstPIS::PIS05
                || pis.cst() == CstPIS::PIS06
                || pis.cst() == CstPIS::PIS07
                || pis.cst() == CstPIS::PIS08
                || pis.cst() == CstPIS::PIS09
            {
                self.xmlw.abrir("PISNT");
                self.xmlw.texto("CST", cst_pis_to_str(pis.cst()));
                self.xmlw.fechar();
            }
            // PISOutr - Q05
            if pis.cst() == CstPIS::PIS49
                || pis.cst() == CstPIS::PIS50
                || pis.cst() == CstPIS::PIS51
                || pis.cst() == CstPIS::PIS52
                || pis.cst() == CstPIS::PIS53
                || pis.cst() == CstPIS::PIS54
                || pis.cst() == CstPIS::PIS55
                || pis.cst() == CstPIS::PIS56
                || pis.cst() == CstPIS::PIS60
                || pis.cst() == CstPIS::PIS61
                || pis.cst() == CstPIS::PIS62
                || pis.cst() == CstPIS::PIS63
                || pis.cst() == CstPIS::PIS64
                || pis.cst() == CstPIS::PIS65
                || pis.cst() == CstPIS::PIS66
                || pis.cst() == CstPIS::PIS67
                || pis.cst() == CstPIS::PIS70
                || pis.cst() == CstPIS::PIS71
                || pis.cst() == CstPIS::PIS72
                || pis.cst() == CstPIS::PIS73
                || pis.cst() == CstPIS::PIS74
                || pis.cst() == CstPIS::PIS75
                || pis.cst() == CstPIS::PIS98
                || pis.cst() == CstPIS::PIS99
            {
                self.xmlw.abrir("PISOutr");
                self.xmlw.texto("CST", cst_pis_to_str(pis.cst()));
                // Informar os campos Q07 e Q08 se o cálculo do PIS em percentual.
                // caso não seja por valor o padrão será percentual
                if pis.qbcprod() == 0.0 || pis.valiqprod() == 0.0 {
                    self.xmlw.texto("vBC", &decimal(pis.vbc(), 2));
                    self.xmlw.texto("pPIS", &decimal(pis.ppis(), 4));
                } else {
                    // Informar os campos Q10 e Q11 se o cálculo do PIS for em valor.
                    self.xmlw.texto("qBCProd", &decimal(pis.qbcprod(), 4));
                    self.xmlw.texto("vAliqProd", &decimal(pis.valiqprod(), 4));
                }
                self.xmlw.texto("vPIS", &decimal(pis.vpis(), 2));
                self.xmlw.fechar();
            }
            self.xmlw.fechar();
        }
    }

    fn pisst(&mut self, i: usize) {
        let infnfe = self.infnfe;
        // PISST - R01
        let pis_st = &infnfe.det[i].imposto.pisst;
        if pis_st.vbc() > 0.0
            || pis_st.ppis() > 0.0
            || pis_st.qbcprod() > 0.0
            || pis_st.valiqprod() > 0.0
            || pis_st.vpis() > 0.0
        {
            self.xmlw.abrir("PISST");
            // Informar os campos R02 e R03 para cálculo do PIS em percentual.
            // caso não seja por valor o padrão será percentual
            if pis_st.qbcprod() == 0.0 || pis_st.valiqprod() == 0.0 {
                self.xmlw.texto("vBC", &decimal(pis_st.vbc(), 2));
                self.xmlw.texto("pPIS", &decimal(pis_st.ppis(), 4));
            } else {
                // Informar os campos R04 e R05 para cálculo do PIS em valor.
                self.xmlw.texto("qBCProd", &decimal(pis_st.qbcprod(), 4));
                self.xmlw
                    .texto("vAliqProd", &decimal(pis_st.valiqprod(), 4));
            }
            self.xmlw.texto("vPIS", &decimal(pis_st.vpis(), 2));
            self.xmlw
                .texto("indSomaPISST", ind_tot_to_str(pis_st.indsomapisst()));
            self.xmlw.fechar();
        }
    }

    fn cofins(&mut self, i: usize) {
        let infnfe = self.infnfe;
        // COFINS - S01
        let cofins = &infnfe.det[i].imposto.cofins;
        // so o CST basta ja que e obrigatorio
        if cofins.cst() != CstCOFINS::None {
            self.xmlw.abrir("COFINS");
            // COFINSAliq - S02
            if cofins.cst() == CstCOFINS::COFINS01 || cofins.cst() == CstCOFINS::COFINS02 {
                self.xmlw.abrir("COFINSAliq");
                self.xmlw.texto("CST", cst_cofins_to_str(cofins.cst()));
                self.xmlw.texto("vBC", &decimal(cofins.vbc(), 2));
                self.xmlw.texto("pCOFINS", &decimal(cofins.pcofins(), 4));
                self.xmlw.texto("vCOFINS", &decimal(cofins.vcofins(), 2));
                self.xmlw.fechar();
            }
            // COFINSQtde - S03
            if cofins.cst() == CstCOFINS::COFINS03 {
                self.xmlw.abrir("COFINSQtde");
                self.xmlw.texto("CST", cst_cofins_to_str(cofins.cst()));
                self.xmlw.texto("qBCProd", &decimal(cofins.qbcprod(), 4));
                self.xmlw
                    .texto("vAliqProd", &decimal(cofins.valiqprod(), 4));
                self.xmlw.texto("vCOFINS", &decimal(cofins.vcofins(), 2));
                self.xmlw.fechar();
            }
            // COFINSNT - S04
            if cofins.cst() == CstCOFINS::COFINS04
                || cofins.cst() == CstCOFINS::COFINS05
                || cofins.cst() == CstCOFINS::COFINS06
                || cofins.cst() == CstCOFINS::COFINS07
                || cofins.cst() == CstCOFINS::COFINS08
                || cofins.cst() == CstCOFINS::COFINS09
            {
                self.xmlw.abrir("COFINSNT");
                self.xmlw.texto("CST", cst_cofins_to_str(cofins.cst()));
                self.xmlw.fechar();
            }
            // COFINSOutr - S05
            if cofins.cst() == CstCOFINS::COFINS49
                || cofins.cst() == CstCOFINS::COFINS50
                || cofins.cst() == CstCOFINS::COFINS51
                || cofins.cst() == CstCOFINS::COFINS52
                || cofins.cst() == CstCOFINS::COFINS53
                || cofins.cst() == CstCOFINS::COFINS54
                || cofins.cst() == CstCOFINS::COFINS55
                || cofins.cst() == CstCOFINS::COFINS56
                || cofins.cst() == CstCOFINS::COFINS60
                || cofins.cst() == CstCOFINS::COFINS61
                || cofins.cst() == CstCOFINS::COFINS62
                || cofins.cst() == CstCOFINS::COFINS63
                || cofins.cst() == CstCOFINS::COFINS64
                || cofins.cst() == CstCOFINS::COFINS65
                || cofins.cst() == CstCOFINS::COFINS66
                || cofins.cst() == CstCOFINS::COFINS67
                || cofins.cst() == CstCOFINS::COFINS70
                || cofins.cst() == CstCOFINS::COFINS71
                || cofins.cst() == CstCOFINS::COFINS72
                || cofins.cst() == CstCOFINS::COFINS73
                || cofins.cst() == CstCOFINS::COFINS74
                || cofins.cst() == CstCOFINS::COFINS75
                || cofins.cst() == CstCOFINS::COFINS98
                || cofins.cst() == CstCOFINS::COFINS99
            {
                self.xmlw.abrir("COFINSOutr");
                self.xmlw.texto("CST", cst_cofins_to_str(cofins.cst()));
                // Informar os campos S07 e S08 para cálculo da COFINS em percentual.
                // caso não seja por valor o padrão será percentual
                if cofins.qbcprod() == 0.0 || cofins.valiqprod() == 0.0 {
                    self.xmlw.texto("vBC", &decimal(cofins.vbc(), 2));
                    self.xmlw.texto("pCOFINS", &decimal(cofins.pcofins(), 4));
                } else {
                    // Informar os campos S09 e S10 para cálculo da COFINS em valor.
                    self.xmlw.texto("qBCProd", &decimal(cofins.qbcprod(), 4));
                    self.xmlw
                        .texto("vAliqProd", &decimal(cofins.valiqprod(), 4));
                }
                self.xmlw.texto("vCOFINS", &decimal(cofins.vcofins(), 2));
                self.xmlw.fechar();
            }
            self.xmlw.fechar();
        }
    }

    fn cofinsst(&mut self, i: usize) {
        let infnfe = self.infnfe;
        // COFINSST - T01
        let cofins_st = &infnfe.det[i].imposto.cofinsst;
        if cofins_st.vbc() > 0.0
            || cofins_st.pcofins() > 0.0
            || cofins_st.qbcprod() > 0.0
            || cofins_st.valiqprod() > 0.0
            || cofins_st.vcofins() > 0.0
        {
            self.xmlw.abrir("COFINSST");
            // Informar os campos T02 e T03 para cálculo da COFINS Substituição Tributária em percentual.
            // caso não seja por valor o padrão será percentual
            if cofins_st.qbcprod() == 0.0 || cofins_st.valiqprod() == 0.0 {
                self.xmlw.texto("vBC", &decimal(cofins_st.vbc(), 2));
                self.xmlw.texto("pCOFINS", &decimal(cofins_st.pcofins(), 4));
            } else {
                // Informar os campos T04 e T05 para cálculo da COFINS Substituição Tributária em valor.
                self.xmlw.texto("qBCProd", &decimal(cofins_st.qbcprod(), 4));
                self.xmlw
                    .texto("vAliqProd", &decimal(cofins_st.valiqprod(), 4));
            }
            self.xmlw.texto("vCOFINS", &decimal(cofins_st.vcofins(), 2));
            self.xmlw.texto(
                "indSomaCOFINSST",
                ind_tot_to_str(cofins_st.indsomacofinsst()),
            );
            self.xmlw.fechar();
        }
    }

    fn issqn(&mut self, i: usize) {
        let infnfe = self.infnfe;
        // ISSQN - U01
        let issqn = &infnfe.det[i].imposto.issqn;
        // item sem ICMS e sem ISSQN é válido para contribuinte exclusivo do IBS/CBS (NT 2026.007, RV B25-90)
        if !issqn.is_empty()
            && infnfe.det[i].imposto.icms.cst() == CstICMS::None
            && infnfe.det[i].imposto.icms.csosn() == CsosnICMS::None
            && !infnfe.det[i].imposto.icms.has_vicmsprevisto()
        {
            self.xmlw.abrir("ISSQN");
            self.xmlw.texto("vBC", &decimal(issqn.vbc(), 2));
            self.xmlw.texto("vAliq", &decimal(issqn.valiq(), 4));
            self.xmlw.texto("vISSQN", &decimal(issqn.vissqn(), 2));
            self.xmlw.texto("cMunFG", &issqn.cmunfg().to_string());
            self.xmlw.texto("cListServ", issqn.clistserv());
            if issqn.vdeducao() > 0.0 {
                self.xmlw.texto("vDeducao", &decimal(issqn.vdeducao(), 2));
            }
            if issqn.voutro() > 0.0 {
                self.xmlw.texto("vOutro", &decimal(issqn.voutro(), 2));
            }
            if issqn.vdescincond() > 0.0 {
                self.xmlw
                    .texto("vDescIncond", &decimal(issqn.vdescincond(), 2));
            }
            if issqn.vdesccond() > 0.0 {
                self.xmlw.texto("vDescCond", &decimal(issqn.vdesccond(), 2));
            }
            if issqn.vissret() > 0.0 {
                self.xmlw.texto("vISSRet", &decimal(issqn.vissret(), 2));
            }
            self.xmlw.texto("indISS", ind_iss_to_str(issqn.indiss()));
            if !issqn.cservico().is_empty() {
                self.xmlw.texto("cServico", issqn.cservico());
            }
            if issqn.cmun() > 0 {
                self.xmlw.texto("cMun", &issqn.cmun().to_string());
            }
            if issqn.cpais() > 0 {
                self.xmlw.texto("cPais", &issqn.cpais().to_string());
            }
            if !issqn.nprocesso().is_empty() {
                self.xmlw.texto("nProcesso", issqn.nprocesso());
            }
            self.xmlw
                .texto("indIncentivo", ind_incentivo_to_str(issqn.indincentivo()));
            self.xmlw.fechar();
        }
    }

    fn imposto_devol(&mut self, i: usize) {
        let infnfe = self.infnfe;
        // impostoDevol - UA01
        if infnfe.det[i].impostodevol.pdevol() > 0.0 {
            self.xmlw.abrir("impostoDevol");
            self.xmlw
                .texto("pDevol", &decimal(infnfe.det[i].impostodevol.pdevol(), 2));
            self.xmlw.abrir("IPI");
            self.xmlw.texto(
                "vIPIDevol",
                &decimal(infnfe.det[i].impostodevol.vipidevol(), 2),
            );
            self.xmlw.fechar();
            self.xmlw.fechar();
        }
    }

    fn obs_item(&mut self, i: usize) {
        let infnfe = self.infnfe;
        // obsItem - VA01
        let obs_item = &infnfe.det[i].obsitem;
        if !obs_item.obscont.xcampo().is_empty()
            || !obs_item.obscont.xtexto().is_empty()
            || !obs_item.obsfisco.xcampo().is_empty()
            || !obs_item.obsfisco.xtexto().is_empty()
        {
            self.xmlw.abrir("obsItem");
            // obsCont - VA02
            if !obs_item.obscont.xcampo().is_empty() || !obs_item.obscont.xtexto().is_empty() {
                self.xmlw.abrir("obsCont");
                self.xmlw.atributo("xCampo", obs_item.obscont.xcampo());
                self.xmlw.texto("xTexto", obs_item.obscont.xtexto());
                self.xmlw.fechar();
            }
            // obsFisco - VA05
            if !obs_item.obsfisco.xcampo().is_empty() || !obs_item.obsfisco.xtexto().is_empty() {
                self.xmlw.abrir("obsFisco");
                self.xmlw.atributo("xCampo", obs_item.obsfisco.xcampo());
                self.xmlw.texto("xTexto", obs_item.obsfisco.xtexto());
                self.xmlw.fechar();
            }
            self.xmlw.fechar();
        }
    }

    fn total(&mut self) {
        let infnfe = self.infnfe;
        let icms_tot = &infnfe.total.icmstot;
        let issqn_tot = &infnfe.total.issqntot;
        let ret_trib = &infnfe.total.rettrib;
        // total - W01
        self.xmlw.abrir("total");
        if infnfe.total.has_vprodliqtot() {
            // W01a
            self.xmlw
                .texto("vProdLiqTot", &decimal(infnfe.total.vprodliqtot(), 2));
        }
        // ICMSTot - W02
        self.xmlw.abrir("ICMSTot");
        self.xmlw.texto("vBC", &decimal(icms_tot.vbc(), 2));
        self.xmlw.texto("vICMS", &decimal(icms_tot.vicms(), 2));
        self.xmlw
            .texto("vICMSDeson", &decimal(icms_tot.vicmsdeson(), 2));
        if icms_tot.vfcpufdest() > 0.0 {
            self.xmlw
                .texto("vFCPUFDest", &decimal(icms_tot.vfcpufdest(), 2));
        }
        if icms_tot.vicmsufdest() > 0.0 {
            self.xmlw
                .texto("vICMSUFDest", &decimal(icms_tot.vicmsufdest(), 2));
        }
        if icms_tot.vicmsufremet() > 0.0 {
            self.xmlw
                .texto("vICMSUFRemet", &decimal(icms_tot.vicmsufremet(), 2));
        }
        self.xmlw.texto("vFCP", &decimal(icms_tot.vfcp(), 2));
        self.xmlw.texto("vBCST", &decimal(icms_tot.vbcst(), 2));
        self.xmlw.texto("vST", &decimal(icms_tot.vst(), 2));
        self.xmlw.texto("vFCPST", &decimal(icms_tot.vfcpst(), 2));
        self.xmlw
            .texto("vFCPSTRet", &decimal(icms_tot.vfcpstret(), 2));
        self.xmlw.texto("qBCMono", &decimal(icms_tot.qbcmono(), 2));
        self.xmlw
            .texto("vICMSMono", &decimal(icms_tot.vicmsmono(), 2));
        self.xmlw
            .texto("qBCMonoReten", &decimal(icms_tot.qbcmonoreten(), 2));
        self.xmlw
            .texto("vICMSMonoReten", &decimal(icms_tot.vicmsmonoreten(), 2));
        self.xmlw
            .texto("qBCMonoRet", &decimal(icms_tot.qbcmonoret(), 2));
        self.xmlw
            .texto("vICMSMonoRet", &decimal(icms_tot.vicmsmonoret(), 2));
        self.xmlw.texto("vProd", &decimal(icms_tot.vprod(), 2));
        self.xmlw.texto("vFrete", &decimal(icms_tot.vfrete(), 2));
        self.xmlw.texto("vSeg", &decimal(icms_tot.vseg(), 2));
        self.xmlw.texto("vDesc", &decimal(icms_tot.vdesc(), 2));
        self.xmlw.texto("vII", &decimal(icms_tot.vii(), 2));
        self.xmlw.texto("vIPI", &decimal(icms_tot.vipi(), 2));
        self.xmlw
            .texto("vIPIDevol", &decimal(icms_tot.vipidevol(), 2));
        self.xmlw.texto("vPIS", &decimal(icms_tot.vpis(), 2));
        self.xmlw.texto("vCOFINS", &decimal(icms_tot.vcofins(), 2));
        self.xmlw.texto("vOutro", &decimal(icms_tot.voutro(), 2));
        self.xmlw.texto("vNF", &decimal(icms_tot.vnf(), 2));
        if icms_tot.vtottrib() > 0.0 {
            self.xmlw
                .texto("vTotTrib", &decimal(icms_tot.vtottrib(), 2));
        }
        self.xmlw.fechar();
        // ISSQNtot - W17
        if issqn_tot.vserv() > 0.0
            || issqn_tot.vbc() > 0.0
            || issqn_tot.viss() > 0.0
            || issqn_tot.vpis() > 0.0
            || issqn_tot.vcofins() > 0.0
        {
            self.xmlw.abrir("ISSQNtot");
            if issqn_tot.vserv() > 0.0 {
                self.xmlw.texto("vServ", &decimal(issqn_tot.vserv(), 2));
            }
            if issqn_tot.vbc() > 0.0 {
                self.xmlw.texto("vBC", &decimal(issqn_tot.vbc(), 2));
            }
            if issqn_tot.viss() > 0.0 {
                self.xmlw.texto("vISS", &decimal(issqn_tot.viss(), 2));
            }
            if issqn_tot.vpis() > 0.0 {
                self.xmlw.texto("vPIS", &decimal(issqn_tot.vpis(), 2));
            }
            if issqn_tot.vcofins() > 0.0 {
                self.xmlw.texto("vCOFINS", &decimal(issqn_tot.vcofins(), 2));
            }
            self.xmlw.texto(
                "dCompet",
                &data_para_str(issqn_tot.dcompet(), FormatoData::Data),
            );
            if issqn_tot.vdeducao() > 0.0 {
                self.xmlw
                    .texto("vDeducao", &decimal(issqn_tot.vdeducao(), 2));
            }
            if issqn_tot.voutro() > 0.0 {
                self.xmlw.texto("vOutro", &decimal(issqn_tot.voutro(), 2));
            }
            if issqn_tot.vdescincond() > 0.0 {
                self.xmlw
                    .texto("vDescIncond", &decimal(issqn_tot.vdescincond(), 2));
            }
            if issqn_tot.vdesccond() > 0.0 {
                self.xmlw
                    .texto("vDescCond", &decimal(issqn_tot.vdesccond(), 2));
            }
            if issqn_tot.vissret() > 0.0 {
                self.xmlw.texto("vISSRet", &decimal(issqn_tot.vissret(), 2));
            }
            if issqn_tot.cregtrib() != CRegTrib::None {
                self.xmlw
                    .texto("cRegTrib", c_reg_trib_to_str(issqn_tot.cregtrib()));
            }
            self.xmlw.fechar();
        }
        // retTrib - W23
        if ret_trib.vretpis() > 0.0
            || ret_trib.vretcofins() > 0.0
            || ret_trib.vretcsll() > 0.0
            || ret_trib.vbcirrf() > 0.0
            || ret_trib.virrf() > 0.0
            || ret_trib.vbcretprev() > 0.0
            || ret_trib.vretprev() > 0.0
        {
            self.xmlw.abrir("retTrib");
            if ret_trib.vretpis() > 0.0 {
                self.xmlw.texto("vRetPIS", &decimal(ret_trib.vretpis(), 2));
            }
            if ret_trib.vretcofins() > 0.0 {
                self.xmlw
                    .texto("vRetCOFINS", &decimal(ret_trib.vretcofins(), 2));
            }
            if ret_trib.vretcsll() > 0.0 {
                self.xmlw
                    .texto("vRetCSLL", &decimal(ret_trib.vretcsll(), 2));
            }
            if ret_trib.vbcirrf() > 0.0 {
                self.xmlw.texto("vBCIRRF", &decimal(ret_trib.vbcirrf(), 2));
            }
            if ret_trib.virrf() > 0.0 {
                self.xmlw.texto("vIRRF", &decimal(ret_trib.virrf(), 2));
            }
            if ret_trib.vbcretprev() > 0.0 {
                self.xmlw
                    .texto("vBCRetPrev", &decimal(ret_trib.vbcretprev(), 2));
            }
            if ret_trib.vretprev() > 0.0 {
                self.xmlw
                    .texto("vRetPrev", &decimal(ret_trib.vretprev(), 2));
            }
            self.xmlw.fechar();
        }
        self.is_tot_ibscbs_tot();
        self.xmlw.fechar();
    }

    fn transp(&mut self) {
        let infnfe = self.infnfe;
        // transp - X01
        let transp = &infnfe.transp;
        let transporta = &transp.transporta;
        let ret_transp = &transp.rettransp;
        let veic_transp = &transp.veictransp;
        self.xmlw.abrir("transp");
        self.xmlw
            .texto("modFrete", mod_frete_to_str(transp.modfrete()));
        // transporta - X03
        if transp.modfrete() != ModFrete::SemFrete
            && (!transporta.cnpj().is_empty()
                || !transporta.cpf().is_empty()
                || !transporta.xnome().is_empty()
                || !transporta.ie().is_empty()
                || !transporta.xender().is_empty()
                || !transporta.xmun().is_empty()
                || !transporta.uf().is_empty())
        {
            self.xmlw.abrir("transporta");
            if !transporta.cnpj().is_empty() {
                self.xmlw.texto("CNPJ", transporta.cnpj());
            } else if !transporta.cpf().is_empty() {
                self.xmlw.texto("CPF", transporta.cpf());
            }
            if !transporta.xnome().is_empty() {
                self.xmlw.texto("xNome", transporta.xnome());
            }
            if !transporta.ie().is_empty() {
                self.xmlw.texto("IE", transporta.ie());
            }
            if !transporta.xender().is_empty() {
                self.xmlw.texto("xEnder", transporta.xender());
            }
            if !transporta.xmun().is_empty() {
                self.xmlw.texto("xMun", transporta.xmun());
            }
            if !transporta.uf().is_empty() {
                self.xmlw.texto("UF", transporta.uf());
            }
            self.xmlw.fechar();
        }
        // retTransp - X11
        if ret_transp.vserv() > 0.0
            || ret_transp.vbcret() > 0.0
            || ret_transp.picmsret() > 0.0
            || ret_transp.vicmsret() > 0.0
            || !ret_transp.cfop().is_empty()
            || ret_transp.cmunfg() > 0
        {
            self.xmlw.abrir("retTransp");
            self.xmlw.texto("vServ", &decimal(ret_transp.vserv(), 2));
            self.xmlw.texto("vBCRet", &decimal(ret_transp.vbcret(), 2));
            self.xmlw
                .texto("pICMSRet", &decimal(ret_transp.picmsret(), 4));
            self.xmlw
                .texto("vICMSRet", &decimal(ret_transp.vicmsret(), 2));
            self.xmlw.texto("CFOP", ret_transp.cfop());
            self.xmlw.texto("cMunFG", &ret_transp.cmunfg().to_string());
            self.xmlw.fechar();
        }
        // veicTransp - X18
        if !veic_transp.placa().is_empty()
            || !veic_transp.uf().is_empty()
            || !veic_transp.rntc().is_empty()
        {
            self.xmlw.abrir("veicTransp");
            self.xmlw.texto("placa", veic_transp.placa());
            self.xmlw.texto("UF", veic_transp.uf());
            if !veic_transp.rntc().is_empty() {
                self.xmlw.texto("RNTC", veic_transp.rntc());
            }
            self.xmlw.fechar();
        }
        // reboque - X22
        if transp.reboque.count() > 0 {
            for i in 0..transp.reboque.count() {
                let reboque = &transp.reboque[i];
                self.xmlw.abrir("reboque");
                self.xmlw.texto("placa", reboque.placa());
                self.xmlw.texto("UF", reboque.uf());
                if !reboque.rntc().is_empty() {
                    self.xmlw.texto("RNTC", reboque.rntc());
                }
                self.xmlw.fechar();
            }
        }
        // continuacao de X01
        if !transp.vagao().is_empty() {
            self.xmlw.texto("vagao", transp.vagao());
        }
        if !transp.balsa().is_empty() {
            self.xmlw.texto("balsa", transp.balsa());
        }
        // vol - X26
        if transp.vol.count() > 0 {
            for i in 0..transp.vol.count() {
                let vol = &transp.vol[i];
                self.xmlw.abrir("vol");
                if vol.qvol() > 0.0 {
                    self.xmlw.texto("qVol", &vol.qvol().to_string());
                }
                if !vol.esp().is_empty() {
                    self.xmlw.texto("esp", vol.esp());
                }
                if !vol.marca().is_empty() {
                    self.xmlw.texto("marca", vol.marca());
                }
                if !vol.nvol().is_empty() {
                    self.xmlw.texto("nVol", vol.nvol());
                }
                if vol.pesol() > 0.0 {
                    self.xmlw.texto("pesoL", &decimal(vol.pesol(), 3));
                }
                if vol.pesob() > 0.0 {
                    self.xmlw.texto("pesoB", &decimal(vol.pesob(), 3));
                }
                // lacres - X33
                if vol.lacres.count() > 0 {
                    for j in 0..vol.lacres.count() {
                        self.xmlw.abrir("lacres");
                        self.xmlw.texto("nLacre", vol.lacres[j].nlacre());
                        self.xmlw.fechar();
                    }
                }
                self.xmlw.fechar();
            }
        }
        self.xmlw.fechar();
    }

    fn cobr(&mut self) {
        let infnfe = self.infnfe;
        // cobr - Y01
        let cobr = &infnfe.cobr;
        let fat = &cobr.fat;
        if !fat.nfat().is_empty()
            || fat.vorig() > 0.0
            || fat.vdesc() > 0.0
            || fat.vliq() > 0.0
            || cobr.dup.count() > 0
        {
            self.xmlw.abrir("cobr");
            // fat - Y02
            if !fat.nfat().is_empty() || fat.vorig() > 0.0 || fat.vdesc() > 0.0 || fat.vliq() > 0.0
            {
                self.xmlw.abrir("fat");
                if !fat.nfat().is_empty() {
                    self.xmlw.texto("nFat", fat.nfat());
                }
                if fat.vorig() > 0.0 {
                    self.xmlw.texto("vOrig", &decimal(fat.vorig(), 2));
                }
                if fat.vdesc() > 0.0 {
                    self.xmlw.texto("vDesc", &decimal(fat.vdesc(), 2));
                }
                if fat.vliq() > 0.0 {
                    self.xmlw.texto("vLiq", &decimal(fat.vliq(), 2));
                }
                self.xmlw.fechar();
            }
            // dup - Y07
            if cobr.dup.count() > 0 {
                for i in 0..cobr.dup.count() {
                    let dup = &cobr.dup[i];
                    self.xmlw.abrir("dup");
                    if !dup.ndup().is_empty() {
                        self.xmlw.texto("nDup", dup.ndup());
                    }
                    if dup.dvenc().is_some() {
                        self.xmlw
                            .texto("dVenc", &data_para_str(dup.dvenc(), FormatoData::Data));
                    }
                    self.xmlw.texto("vDup", &decimal(dup.vdup(), 2));
                    self.xmlw.fechar();
                }
            }
            self.xmlw.fechar();
        }
    }

    fn pag(&mut self) {
        let infnfe = self.infnfe;
        // pag - YA01
        let pag = &infnfe.pag;
        if pag.detpag.count() > 0 || pag.vtroco() > 0.0 {
            self.xmlw.abrir("pag");
            // detPag - YA01a
            if pag.detpag.count() > 0 {
                for i in 0..pag.detpag.count() {
                    let det_pag = &pag.detpag[i];
                    let card = &det_pag.card;
                    self.xmlw.abrir("detPag");
                    if det_pag.indpag() != IndPag::None {
                        self.xmlw.texto("indPag", ind_pag_to_str(det_pag.indpag()));
                    }
                    self.xmlw.texto("tPag", t_pag_to_str(det_pag.tpag()));
                    if !det_pag.xpag().is_empty() {
                        self.xmlw.texto("xPag", det_pag.xpag());
                    }
                    self.xmlw.texto("vPag", &decimal(det_pag.vpag(), 2));
                    if det_pag.dpag().is_some() {
                        self.xmlw.texto("dPag", det_pag.dpag().unwrap_or_default());
                    }
                    if !det_pag.cnpjpag().is_empty() || det_pag.ufpag() != UF::None {
                        self.xmlw.texto("CNPJPag", det_pag.cnpjpag());
                        self.xmlw.texto("UFPag", uf_to_str(det_pag.ufpag()));
                    }
                    // card - YA04
                    if card.tpintegra() != TpIntegra::None
                        || !card.cnpj().is_empty()
                        || card.tband() != TBand::None
                        || !card.caut().is_empty()
                        || !card.cnpjreceb().is_empty()
                        || !card.idtermpag().is_empty()
                    {
                        self.xmlw.abrir("card");
                        self.xmlw
                            .texto("tpIntegra", tp_integra_to_str(card.tpintegra()));
                        if !card.cnpj().is_empty() {
                            self.xmlw.texto("CNPJ", card.cnpj());
                        }
                        if card.tband() != TBand::None {
                            self.xmlw.texto("tBand", t_band_to_str(card.tband()));
                        }
                        if !card.caut().is_empty() {
                            self.xmlw.texto("cAut", card.caut());
                        }
                        if !card.cnpjreceb().is_empty() {
                            self.xmlw.texto("CNPJReceb", card.cnpjreceb());
                        }
                        if !card.idtermpag().is_empty() {
                            self.xmlw.texto("idTermPag", card.idtermpag());
                        }
                        self.xmlw.fechar();
                    }
                    self.xmlw.fechar();
                }
            }
            // vTroco dentro de YA01
            if pag.vtroco() > 0.0 {
                self.xmlw.texto("vTroco", &decimal(pag.vtroco(), 2));
            }
            self.xmlw.fechar();
        }
    }

    fn inf_intermed(&mut self) {
        let infnfe = self.infnfe;
        // YB01 - infIntermed
        let inf_intermed = &infnfe.infintermed;
        if !inf_intermed.cnpj().is_empty() || !inf_intermed.idcadinttran().is_empty() {
            self.xmlw.abrir("infIntermed");
            self.xmlw.texto("CNPJ", inf_intermed.cnpj());
            self.xmlw
                .texto("idCadIntTran", &inf_intermed.idcadinttran());
            self.xmlw.fechar();
        }
    }

    fn inf_adic(&mut self) {
        let infnfe = self.infnfe;
        // infAdic - Z01
        let inf_adic = &infnfe.infadic;
        if !inf_adic.infadfisco().is_empty()
            || !inf_adic.infcpl().is_empty()
            || inf_adic.obscont.count() > 0
            || inf_adic.obsfisco.count() > 0
            || inf_adic.procref.count() > 0
        {
            self.xmlw.abrir("infAdic");
            if !inf_adic.infadfisco().is_empty() {
                self.xmlw.texto("infAdFisco", inf_adic.infadfisco());
            }
            if !inf_adic.infcpl().is_empty() {
                self.xmlw.texto("infCpl", inf_adic.infcpl());
            }
            // obsCont - Z04
            if inf_adic.obscont.count() > 0 {
                for i in 0..inf_adic.obscont.count() {
                    self.xmlw.abrir("obsCont");
                    self.xmlw.atributo("xCampo", inf_adic.obscont[i].xcampo());
                    self.xmlw.texto("xTexto", inf_adic.obscont[i].xtexto());
                    self.xmlw.fechar();
                }
            }
            // obsFisco - Z07
            if inf_adic.obsfisco.count() > 0 {
                for i in 0..inf_adic.obsfisco.count() {
                    self.xmlw.abrir("obsFisco");
                    self.xmlw.atributo("xCampo", inf_adic.obsfisco[i].xcampo());
                    self.xmlw.texto("xTexto", inf_adic.obsfisco[i].xtexto());
                    self.xmlw.fechar();
                }
            }
            // procRef - Z10
            if inf_adic.procref.count() > 0 {
                for i in 0..inf_adic.procref.count() {
                    let proc_ref = &inf_adic.procref[i];
                    self.xmlw.abrir("procRef");
                    self.xmlw.texto("nProc", proc_ref.nproc());
                    self.xmlw
                        .texto("indProc", ind_proc_to_str(proc_ref.indproc()));
                    if proc_ref.tpato() != TpAto::None {
                        self.xmlw.texto("tpAto", tp_ato_to_str(proc_ref.tpato()));
                    }
                    self.xmlw.fechar();
                }
            }
            self.xmlw.fechar();
        }
    }

    fn exporta(&mut self) {
        let infnfe = self.infnfe;
        // exporta - ZA01
        let exporta = &infnfe.exporta;
        if !exporta.ufsaidapais().is_empty()
            || !exporta.xlocexporta().is_empty()
            || !exporta.xlocdespacho().is_empty()
        {
            self.xmlw.abrir("exporta");
            self.xmlw.texto("UFSaidaPais", exporta.ufsaidapais());
            self.xmlw.texto("xLocExporta", exporta.xlocexporta());
            if !exporta.xlocdespacho().is_empty() {
                self.xmlw.texto("xLocDespacho", exporta.xlocdespacho());
            }
            self.xmlw.fechar();
        }
    }

    fn compra(&mut self) {
        let infnfe = self.infnfe;
        // compra - ZB01
        let compra = &infnfe.compra;
        if !compra.xnemp().is_empty() || !compra.xped().is_empty() || !compra.xcont().is_empty() {
            self.xmlw.abrir("compra");
            if !compra.xnemp().is_empty() {
                self.xmlw.texto("xNEmp", compra.xnemp());
            }
            if !compra.xped().is_empty() {
                self.xmlw.texto("xPed", compra.xped());
            }
            if !compra.xcont().is_empty() {
                self.xmlw.texto("xCont", compra.xcont());
            }
            self.xmlw.fechar();
        }
    }

    fn cana(&mut self) {
        let infnfe = self.infnfe;
        // cana - ZC01
        let cana = &infnfe.cana;
        if !cana.safra().is_empty() || !cana.r#ref().is_empty() {
            self.xmlw.abrir("cana");
            self.xmlw.texto("safra", cana.safra());
            self.xmlw.texto("ref", cana.r#ref());
            // forDia - ZC04
            if cana.fordia.count() > 0 {
                for i in 0..cana.fordia.count() {
                    self.xmlw.abrir("forDia");
                    // ZC05
                    self.xmlw.atributo("dia", &cana.fordia[i].dia().to_string());
                    self.xmlw.texto("qtde", &decimal(cana.fordia[i].qtde(), 10));
                    self.xmlw.fechar();
                }
            }
            // continuacao ZC01
            self.xmlw.texto("qTotMes", &decimal(cana.qtotmes(), 10));
            self.xmlw.texto("qTotAnt", &decimal(cana.qtotant(), 10));
            self.xmlw.texto("qTotGer", &decimal(cana.qtotger(), 10));
            // deduc - ZC10
            if cana.deduc.count() > 0 {
                for i in 0..cana.deduc.count() {
                    self.xmlw.abrir("deduc");
                    self.xmlw.texto("xDed", cana.deduc[i].xded());
                    self.xmlw.texto("vDed", &decimal(cana.deduc[i].vded(), 2));
                    self.xmlw.fechar();
                }
            }
            // continuacao ZC01
            self.xmlw.texto("vFor", &decimal(cana.vfor(), 2));
            self.xmlw.texto("vTotDed", &decimal(cana.vtotded(), 2));
            self.xmlw.texto("vLiqFor", &decimal(cana.vliqfor(), 2));
            self.xmlw.fechar();
        }
    }

    fn inf_resp_tec(&mut self) {
        let infnfe = self.infnfe;
        // infRespTec - ZD01
        let inf_resp_tec = &infnfe.infresptec;
        if !inf_resp_tec.cnpj().is_empty() {
            self.xmlw.abrir("infRespTec");
            self.xmlw.texto("CNPJ", inf_resp_tec.cnpj());
            self.xmlw.texto("xContato", inf_resp_tec.xcontato());
            self.xmlw.texto("email", inf_resp_tec.email());
            self.xmlw.texto("fone", inf_resp_tec.fone());
            // ZD07
            let hash_csrt = inf_resp_tec.hash_csrt_para_chave(mid(infnfe.id(), 3, -1));
            if inf_resp_tec.idcsrt() != 0 && !hash_csrt.is_empty() {
                self.xmlw
                    .texto("idCSRT", &format!("{:02}", inf_resp_tec.idcsrt()));
                self.xmlw.texto("hashCSRT", &hash_csrt);
            }
            self.xmlw.fechar();
        }
    }

    fn agropecuario(&mut self) {
        let infnfe = self.infnfe;
        let agropecuario = &infnfe.agropecuario;
        let defensivos = &agropecuario.defensivo;
        let guia = &agropecuario.guiatransito;
        let tem_defensivos = !defensivos.is_empty();
        let tem_guia = !guia.is_empty();
        if !tem_defensivos && !tem_guia {
            return;
        }
        self.xmlw.abrir("agropecuario");
        for defensivo in defensivos {
            self.xmlw.abrir("defensivo");
            self.xmlw.texto("nReceituario", defensivo.nreceituario());
            self.xmlw.texto("CPFRespTec", defensivo.cpfresptec());
            self.xmlw.fechar();
        }
        if tem_guia {
            self.xmlw.abrir("guiaTransito");
            self.xmlw.texto("tpGuia", &guia.tpguia().to_string());
            self.xmlw.texto("UFGuia", guia.ufguia());
            if !guia.serieguia().is_empty() {
                self.xmlw.texto("serieGuia", guia.serieguia());
            }
            self.xmlw.texto("nGuia", guia.nguia());
            self.xmlw.fechar();
        }
        self.xmlw.fechar();
    }

    fn validar_rtc(&self) -> Result<(), String> {
        let infnfe = self.infnfe;
        for adic in [
            &infnfe.emit.gidentificacaoadicional,
            &infnfe.dest.gidentificacaoadicional,
        ] {
            if !adic.cpfadicional().is_empty() && !adic.cnpjadicional().is_empty() {
                return Err("Informe CPFAdicional ou CNPJAdicional no grupo gIdentificacaoAdicional, não ambos.".into());
            }
        }
        for i in 0..infnfe.det.count() {
            let imposto = &infnfe.det[i].imposto;
            let n_item = infnfe.det[i].prod.nitem();
            let prod = &infnfe.det[i].prod;
            if prod.has_vuncomliq() != prod.has_vprodliq() {
                return Err(format!(
                    "Item {} : informe vUnComLiq e vProdLiq juntos.",
                    n_item
                ));
            }
            let icms = &imposto.icms;
            if icms.has_vicmsprevisto()
                && (icms.cst() != CstICMS::None || icms.csosn() != CsosnICMS::None)
            {
                return Err(format!(
                    "Item {} : informe vICMSPrevisto ou CST/CSOSN do grupo ICMS, não ambos.",
                    n_item
                ));
            }
            let is = &imposto.is;
            if is.cstis().is_empty() && !is.is_empty() {
                return Err(format!("Item {} : informe o CSTIS do grupo IS.", n_item));
            }
            let ibscbs = &imposto.ibscbs;
            if ibscbs.is_empty() {
                continue;
            }
            if ibscbs.cst().is_empty() {
                return Err(format!("Item {} : informe o CST do grupo IBSCBS.", n_item));
            }
            let grupos = (if ibscbs.gibscbs.is_empty() { 0 } else { 1 })
                + (if ibscbs.gibscbsmono.is_empty() { 0 } else { 1 })
                + (if ibscbs.gtransfcred.is_empty() { 0 } else { 1 })
                + (if ibscbs.gajustecompet.is_empty() {
                    0
                } else {
                    1
                });
            if grupos > 1 {
                return Err(format!(
                    "Item {} : informe apenas um dos grupos gIBSCBS, gIBSCBSMono, gTransfCred ou gAjusteCompet.",
                    n_item
                ));
            }
            if !ibscbs.gcredpresoper.is_empty() && !ibscbs.gcredpresibszfm.is_empty() {
                return Err(format!(
                    "Item {} : informe apenas um dos grupos gCredPresOper ou gCredPresIBSZFM.",
                    n_item
                ));
            }
            let mono = &ibscbs.gibscbsmono;
            if (!mono.gibsmonoadrem.is_empty() && !mono.gibsmonoadvalorem.is_empty())
                || (!mono.gcbsmonoadrem.is_empty() && !mono.gcbsmonoadvalorem.is_empty())
            {
                return Err(format!(
                    "Item {} : informe apenas um dos grupos AdRem ou AdValorem da monofasia para cada tributo.",
                    n_item
                ));
            }
            if !ibscbs.gtransfcred.is_empty() && !ibscbs.gtransfcred.competapur().is_some() {
                return Err(format!(
                    "Item {} : informe competApur do grupo gTransfCred.",
                    n_item
                ));
            }
            if !ibscbs.gajustecompet.is_empty() && !ibscbs.gajustecompet.competapur().is_some() {
                return Err(format!(
                    "Item {} : informe competApur do grupo gAjusteCompet.",
                    n_item
                ));
            }
            let zfm = &ibscbs.gcredpresibszfm;
            if !zfm.is_empty()
                && (!zfm.competapur().is_some() || zfm.tpcredpresibszfm() == TpCredPresIBSZFM::None)
            {
                return Err(format!(
                    "Item {} : informe competApur e tpCredPresIBSZFM do grupo gCredPresIBSZFM.",
                    n_item
                ));
            }
            let cred_pres = &ibscbs.gcredpresoper;
            for cp in [&cred_pres.gibscredpres, &cred_pres.gcbscredpres] {
                if cp.vcredpres() > 0.0 && cp.vcredprescondsus() > 0.0 {
                    return Err(format!(
                        "Item {} : informe vCredPres ou vCredPresCondSus, não ambos.",
                        n_item
                    ));
                }
            }
        }
        Ok(())
    }

    fn is(&mut self, i: usize) {
        let infnfe = self.infnfe;
        // IS - UB01
        let is = &infnfe.det[i].imposto.is;
        if is.cstis().is_empty() {
            return;
        }
        self.xmlw.abrir("IS");
        self.xmlw.texto("CSTIS", is.cstis());
        self.xmlw.texto("cClassTribIS", is.cclasstribis());
        if !quase_zero(is.vbcis())
            || !quase_zero(is.pis())
            || !quase_zero(is.adremis())
            || !is.utrib().is_empty()
            || !quase_zero(is.qtrib())
            || !quase_zero(is.vis())
        {
            self.xmlw.texto("vBCIS", &dec2(is.vbcis()));
            self.xmlw.texto("pIS", &dec4(is.pis()));
            if is.adremis() > 0.0 {
                self.xmlw.texto("adRemIS", &dec4(is.adremis()));
            }
            if !is.utrib().is_empty() {
                self.xmlw.texto("uTrib", is.utrib());
                self.xmlw.texto("qTrib", &dec4(is.qtrib()));
            }
            self.xmlw.texto("vIS", &dec2(is.vis()));
        }
        self.xmlw.fechar();
    }

    fn ibscbs(&mut self, i: usize) {
        let infnfe = self.infnfe;
        // IBSCBS - UB12
        let ibscbs = &infnfe.det[i].imposto.ibscbs;
        if ibscbs.cst().is_empty() {
            return;
        }
        self.xmlw.abrir("IBSCBS");
        self.xmlw.texto("CST", ibscbs.cst());
        self.xmlw.texto("cClassTrib", ibscbs.cclasstrib());
        if ibscbs.inddoacao() != IndDoacao::None {
            self.xmlw
                .texto("indDoacao", ind_doacao_to_str(ibscbs.inddoacao()));
        }
        // grupos mutuamente exclusivos, verificados em validarRTC()
        if !ibscbs.gibscbs.is_empty() {
            self.g_ibscbs(
                &ibscbs.gibscbs,
                !infnfe.ide.gcompragov.is_empty()
                    || self.config.tabela_class_trib.exige_reducao(ibscbs.cst()),
            );
        } else if !ibscbs.gibscbsmono.is_empty() {
            self.g_ibscbs_mono(&ibscbs.gibscbsmono);
        } else if !ibscbs.gtransfcred.is_empty() {
            // gTransfCred - UB106
            self.xmlw.abrir("gTransfCred");
            // UB106a
            self.xmlw.texto(
                "competApur",
                &formatar_data(ibscbs.gtransfcred.competapur(), "yyyy-MM"),
            );
            self.xmlw.texto("vIBS", &dec2(ibscbs.gtransfcred.vibs()));
            self.xmlw.texto("vCBS", &dec2(ibscbs.gtransfcred.vcbs()));
            self.xmlw.fechar();
        } else if !ibscbs.gajustecompet.is_empty() {
            // gAjusteCompet - UB112
            self.xmlw.abrir("gAjusteCompet");
            self.xmlw.texto(
                "competApur",
                &formatar_data(ibscbs.gajustecompet.competapur(), "yyyy-MM"),
            );
            self.xmlw.texto("vIBS", &dec2(ibscbs.gajustecompet.vibs()));
            self.xmlw.texto("vCBS", &dec2(ibscbs.gajustecompet.vcbs()));
            self.xmlw.fechar();
        }
        if !ibscbs.gtribsn.is_empty() {
            // gTribSN - UB115a
            let sn = &ibscbs.gtribsn;
            self.xmlw.abrir("gTribSN");
            if !sn.gibssn.is_empty() {
                // UB115b
                self.xmlw.abrir("gIBSSN");
                self.xmlw.texto("pIBSSN", &dec4(sn.gibssn.pibssn()));
                self.xmlw.texto("vIBSSN", &dec2(sn.gibssn.vibssn()));
                self.xmlw.fechar();
            }
            // UB115e, obrigatório no grupo
            self.xmlw.abrir("gCBSSN");
            self.xmlw.texto("pCBSSN", &dec4(sn.gcbssn.pcbssn()));
            self.xmlw.texto("vCBSSN", &dec2(sn.gcbssn.vcbssn()));
            self.xmlw.fechar();
            self.xmlw.fechar();
        }
        if !ibscbs.gestornocred.is_empty() {
            // gEstornoCred - UB116
            self.xmlw.abrir("gEstornoCred");
            self.xmlw
                .texto("vIBSEstCred", &dec2(ibscbs.gestornocred.vibsestcred()));
            self.xmlw
                .texto("vCBSEstCred", &dec2(ibscbs.gestornocred.vcbsestcred()));
            if ibscbs.gestornocred.dperda().is_some() {
                // UB118a
                self.xmlw
                    .texto("dPerda", ibscbs.gestornocred.dperda().unwrap_or_default());
            }
            self.xmlw.fechar();
        }
        if !ibscbs.gcredpresoper.is_empty() {
            // gCredPresOper - UB120
            let cred_pres = &ibscbs.gcredpresoper;
            self.xmlw.abrir("gCredPresOper");
            self.xmlw
                .texto("vBCCredPres", &dec2(cred_pres.vbccredpres()));
            self.xmlw.texto("cCredPres", cred_pres.ccredpres());
            if !cred_pres.xdecpag().is_empty() {
                // UB122a
                self.xmlw.texto("xDecPag", cred_pres.xdecpag());
            }
            if !cred_pres.gibscredpres.is_empty() {
                self.g_cred_pres("gIBSCredPres", &cred_pres.gibscredpres);
            }
            if !cred_pres.gcbscredpres.is_empty() {
                self.g_cred_pres("gCBSCredPres", &cred_pres.gcbscredpres);
            }
            self.xmlw.fechar();
        } else if !ibscbs.gcredpresibszfm.is_empty() {
            // gCredPresIBSZFM - UB131
            let zfm = &ibscbs.gcredpresibszfm;
            self.xmlw.abrir("gCredPresIBSZFM");
            self.xmlw
                .texto("competApur", &formatar_data(zfm.competapur(), "yyyy-MM"));
            self.xmlw.texto(
                "tpCredPresIBSZFM",
                tp_cred_pres_ibs_zfm_to_str(zfm.tpcredpresibszfm()),
            );
            self.xmlw
                .texto("vCredPresIBSZFM", &dec2(zfm.vcredpresibszfm()));
            self.xmlw.fechar();
        }
        self.xmlw.fechar();
    }

    fn g_ibscbs(&mut self, g_ibscbs: &GIBSCBS, exige_red: bool) {
        // gIBSCBS - UB15
        // Quando o gRed é obrigatório (compra governamental ou CST com ind_gRed=1) e a alíquota é zero,
        // o grupo é gerado mesmo sem valores (UB26-20, UB45-20 e UB64-20).
        self.xmlw.abrir("gIBSCBS");
        self.xmlw.texto("vBC", &dec2(g_ibscbs.vbc()));
        if !g_ibscbs.gredbc.is_empty() {
            // UB16a
            self.xmlw.abrir("gRedBC");
            if g_ibscbs.gredbc.vredbcibs() > 0.0 {
                self.xmlw
                    .texto("vRedBCIBS", &dec2(g_ibscbs.gredbc.vredbcibs()));
            }
            if g_ibscbs.gredbc.vredbccbs() > 0.0 {
                self.xmlw
                    .texto("vRedBCCBS", &dec2(g_ibscbs.gredbc.vredbccbs()));
            }
            self.xmlw.fechar();
        }
        let uf = &g_ibscbs.gibsuf;
        // UB17
        self.xmlw.abrir("gIBSUF");
        self.xmlw.texto("pIBSUF", &dec4(uf.pibsuf()));
        self.g_dif_dev_trib_red(
            &uf.gdif,
            &uf.gdevtrib,
            &uf.gred,
            exige_red && quase_zero(uf.pibsuf()),
        );
        self.xmlw.texto("vIBSUF", &dec2(uf.vibsuf()));
        self.xmlw.fechar();
        let mun = &g_ibscbs.gibsmun;
        // UB36
        self.xmlw.abrir("gIBSMun");
        self.xmlw.texto("pIBSMun", &dec4(mun.pibsmun()));
        self.g_dif_dev_trib_red(
            &mun.gdif,
            &mun.gdevtrib,
            &mun.gred,
            exige_red && quase_zero(mun.pibsmun()),
        );
        self.xmlw.texto("vIBSMun", &dec2(mun.vibsmun()));
        self.xmlw.fechar();
        self.xmlw.texto("vIBS", &dec2(g_ibscbs.vibs()));
        let cbs = &g_ibscbs.gcbs;
        // UB55
        self.xmlw.abrir("gCBS");
        self.xmlw.texto("pCBS", &dec4(cbs.pcbs()));
        if cbs.indtransicao408() != IndTransicao408::None {
            // UB56a
            self.xmlw.texto(
                "indTransicao408",
                ind_transicao408_to_str(cbs.indtransicao408()),
            );
        }
        self.g_dif_dev_trib_red(
            &cbs.gdif,
            &cbs.gdevtrib,
            &cbs.gred,
            exige_red && quase_zero(cbs.pcbs()),
        );
        if !cbs.galczfmcbs.is_empty() {
            // gALCZFMCBS - UB66a
            let alc = &cbs.galczfmcbs;
            self.xmlw.abrir("gALCZFMCBS");
            self.xmlw
                .texto("tpALCZFMCBS", tp_alc_zfm_cbs_to_str(alc.tpalczfmcbs()));
            if !alc.nprocsuframa().is_empty() {
                self.xmlw.texto("nProcSuframa", alc.nprocsuframa());
            }
            self.xmlw
                .texto("pAliqEfetRegCBS", &dec4(alc.paliqefetregcbs()));
            self.xmlw.texto("vTribRegCBS", &dec2(alc.vtribregcbs()));
            self.xmlw.fechar();
        }
        self.xmlw.texto("vCBS", &dec2(cbs.vcbs()));
        self.xmlw.fechar();
        let reg = &g_ibscbs.gtribregular;
        if !reg.is_empty() {
            // gTribRegular - UB68
            self.xmlw.abrir("gTribRegular");
            self.xmlw.texto("CSTReg", reg.cstreg());
            self.xmlw.texto("cClassTribReg", reg.cclasstribreg());
            self.xmlw
                .texto("pAliqEfetRegIBSUF", &dec4(reg.paliqefetregibsuf()));
            self.xmlw.texto("vTribRegIBSUF", &dec2(reg.vtribregibsuf()));
            self.xmlw
                .texto("pAliqEfetRegIBSMun", &dec4(reg.paliqefetregibsmun()));
            self.xmlw
                .texto("vTribRegIBSMun", &dec2(reg.vtribregibsmun()));
            self.xmlw
                .texto("pAliqEfetRegCBS", &dec4(reg.paliqefetregcbs()));
            self.xmlw.texto("vTribRegCBS", &dec2(reg.vtribregcbs()));
            self.xmlw.fechar();
        }
        let gov = &g_ibscbs.gtribcompragov;
        if !gov.is_empty() {
            // gTribCompraGov - UB82a
            self.xmlw.abrir("gTribCompraGov");
            self.xmlw.texto("pAliqIBSUF", &dec4(gov.paliqibsuf()));
            self.xmlw.texto("vTribIBSUF", &dec2(gov.vtribibsuf()));
            self.xmlw.texto("pAliqIBSMun", &dec4(gov.paliqibsmun()));
            self.xmlw.texto("vTribIBSMun", &dec2(gov.vtribibsmun()));
            self.xmlw.texto("pAliqCBS", &dec4(gov.paliqcbs()));
            self.xmlw.texto("vTribCBS", &dec2(gov.vtribcbs()));
            self.xmlw.fechar();
        }
        self.xmlw.fechar();
    }

    fn g_dif_dev_trib_red(
        &mut self,
        g_dif: &GDif,
        g_dev_trib: &GDevTrib,
        g_red: &GRed,
        gerar_red: bool,
    ) {
        if !g_dif.is_empty() {
            self.xmlw.abrir("gDif");
            self.xmlw.texto("pDif", &dec4(g_dif.pdif()));
            self.xmlw.texto("vDif", &dec2(g_dif.vdif()));
            self.xmlw.fechar();
        }
        if !g_dev_trib.is_empty() {
            self.xmlw.abrir("gDevTrib");
            if g_dev_trib.pdevtrib() > 0.0 {
                self.xmlw.texto("pDevTrib", &dec4(g_dev_trib.pdevtrib()));
            }
            self.xmlw.texto("vDevTrib", &dec2(g_dev_trib.vdevtrib()));
            self.xmlw.fechar();
        }
        if !g_red.is_empty() || gerar_red {
            self.xmlw.abrir("gRed");
            self.xmlw.texto("pRedAliq", &dec4(g_red.predaliq()));
            self.xmlw.texto("pAliqEfet", &dec4(g_red.paliqefet()));
            self.xmlw.fechar();
        }
    }

    fn g_ibscbs_mono(&mut self, g_ibscbs_mono: &GIBSCBSMono) {
        // gIBSCBSMono - UB84
        self.xmlw.abrir("gIBSCBSMono");
        // IBS: AdRem (UB85a) ou AdValorem (UB90)
        let ibs_ad_rem = &g_ibscbs_mono.gibsmonoadrem;
        let ibs_ad_val = &g_ibscbs_mono.gibsmonoadvalorem;
        let mut ibs_ret = None;
        if !ibs_ad_rem.is_empty() {
            self.xmlw.abrir("gIBSMonoAdRem");
            if !ibs_ad_rem.gmonopadrao.is_empty() {
                self.xmlw.abrir("gMonoPadrao");
                self.xmlw
                    .texto("qBCMono", &dec4(ibs_ad_rem.gmonopadrao.qbcmono()));
                self.xmlw
                    .texto("adRemIBS", &dec4(ibs_ad_rem.gmonopadrao.adremibs()));
                self.xmlw
                    .texto("vIBSMono", &dec2(ibs_ad_rem.gmonopadrao.vibsmono()));
                self.xmlw.fechar();
            }
            if !ibs_ad_rem.gmonoreten.is_empty() {
                self.xmlw.abrir("gMonoReten");
                self.xmlw
                    .texto("qBCMonoReten", &dec4(ibs_ad_rem.gmonoreten.qbcmonoreten()));
                self.xmlw.texto(
                    "adRemIBSReten",
                    &dec4(ibs_ad_rem.gmonoreten.adremibsreten()),
                );
                self.xmlw.texto(
                    "vIBSMonoReten",
                    &dec2(ibs_ad_rem.gmonoreten.vibsmonoreten()),
                );
                self.xmlw.fechar();
            }
            ibs_ret = Some((&ibs_ad_rem.gmonoret, &ibs_ad_rem.gpbiodiferenca));
        } else if !ibs_ad_val.is_empty() {
            self.xmlw.abrir("gIBSMonoAdValorem");
            if !ibs_ad_val.gmonopadrao.is_empty() {
                let p = &ibs_ad_val.gmonopadrao;
                self.xmlw.abrir("gMonoPadrao");
                self.xmlw.texto("vBCMono", &dec2(p.vbcmono()));
                self.xmlw.texto("pAliqMonoUF", &dec4(p.paliqmonouf()));
                self.xmlw.texto("vIBSMonoUF", &dec2(p.vibsmonouf()));
                self.xmlw.texto("pAliqMonoMun", &dec4(p.paliqmonomun()));
                self.xmlw.texto("vIBSMonoMun", &dec2(p.vibsmonomun()));
                self.xmlw.texto("vIBSMono", &dec2(p.vibsmono()));
                self.xmlw.fechar();
            }
            if !ibs_ad_val.gmonoreten.is_empty() {
                self.xmlw.abrir("gMonoReten");
                self.xmlw
                    .texto("vBCMonoReten", &dec2(ibs_ad_val.gmonoreten.vbcmonoreten()));
                self.xmlw.texto(
                    "pAliqMonoReten",
                    &dec4(ibs_ad_val.gmonoreten.paliqmonoreten()),
                );
                self.xmlw.texto(
                    "vIBSMonoReten",
                    &dec2(ibs_ad_val.gmonoreten.vibsmonoreten()),
                );
                self.xmlw.fechar();
            }
            ibs_ret = Some((&ibs_ad_val.gmonoret, &ibs_ad_val.gpbiodiferenca));
        }
        if let Some((ibs_ret, ibs_bio)) = ibs_ret {
            if !ibs_ret.is_empty() {
                self.xmlw.abrir("gMonoRet");
                self.xmlw.texto("vIBSMonoRet", &dec2(ibs_ret.vibsmonoret()));
                self.xmlw.fechar();
            }
            if !ibs_bio.is_empty() {
                self.xmlw.abrir("gpBioDiferenca");
                self.xmlw.texto("qBCBioComb", &dec4(ibs_bio.qbcbiocomb()));
                self.xmlw
                    .texto("vIBSDiferenca", &dec2(ibs_bio.vibsdiferenca()));
                self.xmlw.fechar();
            }
            self.xmlw.fechar();
        }
        // CBS: AdRem (UB95a) ou AdValorem (UB100)
        let cbs_ad_rem = &g_ibscbs_mono.gcbsmonoadrem;
        let cbs_ad_val = &g_ibscbs_mono.gcbsmonoadvalorem;
        let mut cbs_ret = None;
        if !cbs_ad_rem.is_empty() {
            self.xmlw.abrir("gCBSMonoAdRem");
            if !cbs_ad_rem.gmonopadrao.is_empty() {
                self.xmlw.abrir("gMonoPadrao");
                self.xmlw
                    .texto("qBCMono", &dec4(cbs_ad_rem.gmonopadrao.qbcmono()));
                self.xmlw
                    .texto("adRemCBS", &dec4(cbs_ad_rem.gmonopadrao.adremcbs()));
                self.xmlw
                    .texto("vCBSMono", &dec2(cbs_ad_rem.gmonopadrao.vcbsmono()));
                self.xmlw.fechar();
            }
            if !cbs_ad_rem.gmonoreten.is_empty() {
                self.xmlw.abrir("gMonoReten");
                self.xmlw
                    .texto("qBCMonoReten", &dec4(cbs_ad_rem.gmonoreten.qbcmonoreten()));
                self.xmlw.texto(
                    "adRemCBSReten",
                    &dec4(cbs_ad_rem.gmonoreten.adremcbsreten()),
                );
                self.xmlw.texto(
                    "vCBSMonoReten",
                    &dec2(cbs_ad_rem.gmonoreten.vcbsmonoreten()),
                );
                self.xmlw.fechar();
            }
            cbs_ret = Some((&cbs_ad_rem.gmonoret, &cbs_ad_rem.gpbiodiferenca));
        } else if !cbs_ad_val.is_empty() {
            self.xmlw.abrir("gCBSMonoAdValorem");
            if !cbs_ad_val.gmonopadrao.is_empty() {
                self.xmlw.abrir("gMonoPadrao");
                self.xmlw
                    .texto("vBCMono", &dec2(cbs_ad_val.gmonopadrao.vbcmono()));
                self.xmlw
                    .texto("pAliqMonoCBS", &dec4(cbs_ad_val.gmonopadrao.paliqmonocbs()));
                self.xmlw
                    .texto("vCBSMono", &dec2(cbs_ad_val.gmonopadrao.vcbsmono()));
                self.xmlw.fechar();
            }
            if !cbs_ad_val.gmonoreten.is_empty() {
                self.xmlw.abrir("gMonoReten");
                self.xmlw
                    .texto("vBCMonoReten", &dec2(cbs_ad_val.gmonoreten.vbcmonoreten()));
                self.xmlw.texto(
                    "pAliqMonoReten",
                    &dec4(cbs_ad_val.gmonoreten.paliqmonoreten()),
                );
                self.xmlw.texto(
                    "vCBSMonoReten",
                    &dec2(cbs_ad_val.gmonoreten.vcbsmonoreten()),
                );
                self.xmlw.fechar();
            }
            cbs_ret = Some((&cbs_ad_val.gmonoret, &cbs_ad_val.gpbiodiferenca));
        }
        if let Some((cbs_ret, cbs_bio)) = cbs_ret {
            if !cbs_ret.is_empty() {
                self.xmlw.abrir("gMonoRet");
                self.xmlw.texto("vCBSMonoRet", &dec2(cbs_ret.vcbsmonoret()));
                self.xmlw.fechar();
            }
            if !cbs_bio.is_empty() {
                self.xmlw.abrir("gpBioDiferenca");
                self.xmlw.texto("qBCBioComb", &dec4(cbs_bio.qbcbiocomb()));
                self.xmlw
                    .texto("vCBSDiferenca", &dec2(cbs_bio.vcbsdiferenca()));
                self.xmlw.fechar();
            }
            self.xmlw.fechar();
        }
        self.xmlw
            .texto("vTotIBSMonoItem", &dec2(g_ibscbs_mono.vtotibsmonoitem()));
        self.xmlw
            .texto("vTotCBSMonoItem", &dec2(g_ibscbs_mono.vtotcbsmonoitem()));
        self.xmlw.fechar();
    }

    fn g_cred_pres(&mut self, grupo: &str, g_cred_pres: &GCredPres) {
        // gIBSCredPres - UB123 / gCBSCredPres - UB127
        self.xmlw.abrir(grupo);
        self.xmlw.texto("pCredPres", &dec4(g_cred_pres.pcredpres()));
        if g_cred_pres.vcredprescondsus() > 0.0 {
            self.xmlw
                .texto("vCredPresCondSus", &dec2(g_cred_pres.vcredprescondsus()));
        } else {
            self.xmlw.texto("vCredPres", &dec2(g_cred_pres.vcredpres()));
        }
        self.xmlw.fechar();
    }

    fn is_tot_ibscbs_tot(&mut self) {
        let infnfe = self.infnfe;
        // os grupos de totais acompanham os grupos informados nos itens
        let mut tem_is = false;
        let mut tem_ibscbs = false;
        let mut tem_g_ibscbs = false;
        let mut tem_mono = false;
        let mut tem_estorno = false;
        let mut tem_trib_sn = false;
        for det in &infnfe.det {
            let imposto = &det.imposto;
            tem_is = tem_is || !imposto.is.cstis().is_empty();
            let ibscbs = &imposto.ibscbs;
            if ibscbs.cst().is_empty() {
                continue;
            }
            tem_ibscbs = true;
            tem_g_ibscbs =
                tem_g_ibscbs || !ibscbs.gibscbs.is_empty() || !ibscbs.gcredpresoper.is_empty();
            tem_mono = tem_mono || !ibscbs.gibscbsmono.is_empty();
            tem_estorno = tem_estorno || !ibscbs.gestornocred.is_empty();
            tem_trib_sn = tem_trib_sn || !ibscbs.gtribsn.is_empty();
        }
        let total = &infnfe.total;
        // ISTot - W31
        if tem_is || !total.istot.is_empty() {
            self.xmlw.abrir("ISTot");
            self.xmlw.texto("vIS", &dec2(total.istot.vis()));
            self.xmlw.fechar();
        }
        // IBSCBSTot - W34
        let tot = &total.ibscbstot;
        if tem_ibscbs || !tot.is_empty() {
            self.xmlw.abrir("IBSCBSTot");
            self.xmlw.texto("vBCIBSCBS", &dec2(tot.vbcibscbs()));
            if tem_g_ibscbs || !tot.gibs.is_empty() {
                // gIBS - W36
                let ibs = &tot.gibs;
                self.xmlw.abrir("gIBS");
                self.xmlw.abrir("gIBSUF");
                self.xmlw.texto("vDif", &dec2(ibs.gibsuf.vdif()));
                self.xmlw.texto("vDevTrib", &dec2(ibs.gibsuf.vdevtrib()));
                self.xmlw.texto("vIBSUF", &dec2(ibs.gibsuf.vibsuf()));
                self.xmlw.fechar();
                self.xmlw.abrir("gIBSMun");
                self.xmlw.texto("vDif", &dec2(ibs.gibsmun.vdif()));
                self.xmlw.texto("vDevTrib", &dec2(ibs.gibsmun.vdevtrib()));
                self.xmlw.texto("vIBSMun", &dec2(ibs.gibsmun.vibsmun()));
                self.xmlw.fechar();
                self.xmlw.texto("vIBS", &dec2(ibs.vibs()));
                self.xmlw.texto("vCredPres", &dec2(ibs.vcredpres()));
                self.xmlw
                    .texto("vCredPresCondSus", &dec2(ibs.vcredprescondsus()));
                self.xmlw.fechar();
            }
            if tem_g_ibscbs || !tot.gcbs.is_empty() {
                // gCBS - W50
                let cbs = &tot.gcbs;
                self.xmlw.abrir("gCBS");
                self.xmlw.texto("vDif", &dec2(cbs.vdif()));
                self.xmlw.texto("vDevTrib", &dec2(cbs.vdevtrib()));
                self.xmlw.texto("vCBS", &dec2(cbs.vcbs()));
                self.xmlw.texto("vCredPres", &dec2(cbs.vcredpres()));
                self.xmlw
                    .texto("vCredPresCondSus", &dec2(cbs.vcredprescondsus()));
                self.xmlw.fechar();
            }
            if tem_mono || !tot.gmono.is_empty() {
                // gMono - W57
                let mono = &tot.gmono;
                self.xmlw.abrir("gMono");
                self.xmlw.texto("vIBSMono", &dec2(mono.vibsmono()));
                self.xmlw.texto("vCBSMono", &dec2(mono.vcbsmono()));
                self.xmlw
                    .texto("vIBSMonoReten", &dec2(mono.vibsmonoreten()));
                self.xmlw
                    .texto("vCBSMonoReten", &dec2(mono.vcbsmonoreten()));
                self.xmlw.texto("vIBSMonoRet", &dec2(mono.vibsmonoret()));
                self.xmlw.texto("vCBSMonoRet", &dec2(mono.vcbsmonoret()));
                self.xmlw.fechar();
            }
            if tem_estorno || !tot.gestornocred.is_empty() {
                // gEstornoCred - W59e
                self.xmlw.abrir("gEstornoCred");
                self.xmlw
                    .texto("vIBSEstCred", &dec2(tot.gestornocred.vibsestcred()));
                self.xmlw
                    .texto("vCBSEstCred", &dec2(tot.gestornocred.vcbsestcred()));
                self.xmlw.fechar();
            }
            if tem_trib_sn || !tot.gtribsn.is_empty() {
                // gTribSN - W59h
                self.xmlw.abrir("gTribSN");
                self.xmlw.texto("vIBSSN", &dec2(tot.gtribsn.vibssn()));
                self.xmlw.texto("vCBSSN", &dec2(tot.gtribsn.vcbssn()));
                self.xmlw.fechar();
            }
            self.xmlw.fechar();
        }
        // vNFTot - W60
        if total.vnftot() > 0.0 {
            self.xmlw.texto("vNFTot", &dec2(total.vnftot()));
        }
    }
}

/// A versão 3 só assina o QR Code na contingência off-line. A versão 2 usa o modelo off-line em
/// qualquer contingência.
pub(crate) fn emissao_offline(versao: VersaoQrCodeNF, tpemis: TpEmis) -> bool {
    if versao == VersaoQrCodeNF::V300 {
        tpemis == TpEmis::ContingenciaOffline
    } else {
        tpemis != TpEmis::Normal
    }
}

/// Identificador do CSC sem os zeros à esquerda.
fn id_csc(config: &ConfigNFe) -> String {
    if config.id_csc().is_empty() {
        return String::new();
    }
    para_int(config.id_csc()).to_string()
}

fn hash_csc(parametros: &str, csc: &str) -> String {
    Sha1::digest(format!("{parametros}{csc}"))
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect()
}

fn inf_nfe_supl(
    cuf: i32,
    tpamb: TpAmb,
    versao: VersaoQrCodeNF,
    parametros: &str,
) -> Result<String, String> {
    let uf = int_to_uf(cuf);
    let url = UrlNFe::qr_code(uf, tpamb, versao);
    let urlchave = UrlNFe::url_chave(uf, tpamb, versao);
    if url.is_empty() || urlchave.is_empty() {
        return Err("Não há endereço de consulta do QR Code para a UF da nota.".into());
    }
    let mut xml = XmlEscritor::new();
    xml.abrir("infNFeSupl");
    xml.texto("qrCode", &format!("{url}?p={parametros}"));
    xml.texto("urlChave", &urlchave);
    Ok(xml.concluir())
}

/// Suplemento da emissão off-line na versão 2 do QR Code, com o DigestValue da assinatura.
pub(crate) fn inf_nfe_supl_offline_v2(
    chave: &str,
    infnfe: &InfNFe,
    config: &ConfigNFe,
    digest_value: &str,
) -> Result<String, String> {
    let ide = &infnfe.ide;
    let versao = config.versao_qr_code();
    let digest: String = digest_value
        .bytes()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let parametros = format!(
        "{chave}|{}|{}|{}|{}|{digest}|{}",
        left(versao_qr_code_nf_to_str(versao), 1),
        tp_amb_to_str(ide.tpamb()),
        formatar_data(ide.dhemi(), "dd"),
        dec2(infnfe.total.icmstot.vnf()),
        id_csc(config),
    );
    let hash = hash_csc(&parametros, config.csc());
    inf_nfe_supl(
        ide.cuf(),
        ide.tpamb(),
        versao,
        &format!("{parametros}|{hash}"),
    )
}

/// Suplemento da emissão off-line na versão 3 do QR Code, assinado com o certificado do emitente.
pub(crate) fn inf_nfe_supl_offline_v3(
    chave: &str,
    infnfe: &InfNFe,
    certificado: &Certificado,
) -> Result<String, String> {
    let ide = &infnfe.ide;
    let dest = &infnfe.dest;
    let (tipo, documento) = if !dest.cnpj().is_empty() {
        ("1", dest.cnpj())
    } else if !dest.cpf().is_empty() {
        ("2", dest.cpf())
    } else if !dest.idestrangeiro().is_empty() {
        ("3", "")
    } else {
        ("", "")
    };
    let parametros = format!(
        "{chave}|3|{}|{}|{}|{tipo}|{documento}",
        tp_amb_to_str(ide.tpamb()),
        formatar_data(ide.dhemi(), "dd"),
        dec2(infnfe.total.icmstot.vnf()),
    );
    let assinatura = certificado
        .assinar_sha1(parametros.as_bytes())
        .map_err(|erro| {
            format!("Erro ao assinar o QR Code da nota em contingência off-line. {erro}")
        })?;
    inf_nfe_supl(
        ide.cuf(),
        ide.tpamb(),
        VersaoQrCodeNF::V300,
        &format!("{parametros}|{assinatura}"),
    )
}

/// XML do protocolo de autorização.
pub(crate) fn prot_nfe(protocolo: &ProtNFe) -> String {
    let mut xml = XmlEscritor::new();
    xml.abrir("protNFe");
    xml.atributo("versao", protocolo.versao());
    xml.abrir("infProt");
    if !protocolo.id().is_empty() {
        xml.atributo("Id", protocolo.id());
    }
    xml.texto("tpAmb", tp_amb_to_str(protocolo.tpamb()));
    xml.texto("verAplic", protocolo.veraplic());
    xml.texto("chNFe", protocolo.chnfe());
    xml.texto(
        "dhRecbto",
        &data_para_str(protocolo.dhrecbto(), FormatoData::Iso),
    );
    if !protocolo.nprot().is_empty() {
        xml.texto("nProt", protocolo.nprot());
    }
    if !protocolo.digval().is_empty() {
        xml.texto("digVal", protocolo.digval());
    }
    xml.texto("cStat", &protocolo.cstat().to_string());
    xml.texto("xMotivo", protocolo.xmotivo());
    for mensagem in protocolo.mensagens() {
        if mensagem.texto().is_empty() {
            continue;
        }
        if !mensagem.codigo().is_empty() {
            xml.texto("cMsg", mensagem.codigo());
        }
        xml.texto("xMsg", mensagem.texto());
    }
    xml.concluir()
}

/// Nota autorizada: a nota assinada seguida do protocolo.
pub(crate) fn nfe_proc(nfe: &str, protocolo: &ProtNFe) -> String {
    let mut xml = XmlEscritor::new();
    xml.abrir("nfeProc");
    xml.atributo("xmlns", NAMESPACE_NFE);
    xml.atributo("versao", protocolo.versao());
    xml.trecho(nfe);
    xml.trecho(&prot_nfe(protocolo));
    xml.concluir()
}

fn dec2(valor: f64) -> String {
    decimal(valor, 2)
}

fn dec4(valor: f64) -> String {
    decimal(valor, 4)
}
