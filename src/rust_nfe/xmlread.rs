// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::Nfe;
use super::grupos::{
    DfeReferenciado, GCBSMonoAdRem, GCBSMonoAdValorem, GCBSMonoRet, GCBSpBioDiferenca, GCompraGov,
    GContranotaPR, GCredPres, GDevTrib, GDif, GIBSCBS, GIBSCBSMono, GIBSMonoAdRem,
    GIBSMonoAdValorem, GIBSMonoRet, GIBSpBioDiferenca, GIdentificacaoAdicional, GPagAntecipado,
    GRed, GTribSN, IbsCbs, IbsCbsTot, IdentProd, Is, IsTot,
};
use crate::base::convdf::{str_to_modelo_df, str_to_tp_amb, str_to_uf};
use crate::base::utilitario::{extrair, ler_data, para_f64, para_int};
use crate::base::xml::XmlLeitor;
use crate::convnf::{
    str_to_c_ativ_sn, str_to_c_ind_op_cn, str_to_c_reg_trib, str_to_cond_veic, str_to_crt,
    str_to_csosn_icms, str_to_cst_cofins, str_to_cst_icms, str_to_cst_ipi, str_to_cst_pis,
    str_to_fin_nfe, str_to_id_dest, str_to_ind_automotor, str_to_ind_bem_movel_usado,
    str_to_ind_deduz_deson, str_to_ind_doacao, str_to_ind_escala, str_to_ind_final,
    str_to_ind_ie_dest, str_to_ind_import, str_to_ind_incentivo, str_to_ind_intermed,
    str_to_ind_iss, str_to_ind_pag, str_to_ind_pres, str_to_ind_proc, str_to_ind_ref_perda,
    str_to_ind_tot, str_to_ind_transicao408, str_to_mod_bc, str_to_mod_bc_st, str_to_mod_frete,
    str_to_mot_des_icms, str_to_mot_red_ad_rem, str_to_orig, str_to_proc_emi, str_to_t_band,
    str_to_t_pag, str_to_tp_alc_zfm_cbs, str_to_tp_arma, str_to_tp_ato,
    str_to_tp_cred_pres_ibs_zfm, str_to_tp_emis, str_to_tp_ente_gov, str_to_tp_ident_prod,
    str_to_tp_imp, str_to_tp_integra, str_to_tp_intermedio, str_to_tp_nf, str_to_tp_nf_credito,
    str_to_tp_nf_debito, str_to_tp_op, str_to_tp_oper_gov, str_to_tp_regime_ibscbs, str_to_tp_rest,
    str_to_tp_via_transp,
};

/// Lê o XML de uma nota, com ou sem protocolo, para os grupos de [`Nfe`].
pub(crate) struct XmlRead<'a> {
    nota: &'a mut Nfe,
}

impl<'a> XmlRead<'a> {
    pub fn new(nota: &'a mut Nfe) -> Self {
        Self { nota }
    }

    /// Falha quando o XML é malformado ou não contém uma nota.
    pub fn importar(mut self, conteudo: &str) -> Result<(), String> {
        let xml = &mut XmlLeitor::new(conteudo)?;
        let mut encontrou = false;
        while !xml.acabou() {
            if xml.inicio() {
                match xml.nome() {
                    "NFe" => {
                        encontrou = true;
                        self.nota.set_xml_original(format!(
                            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>{}",
                            extrair(conteudo, "<NFe xmlns", "</NFe>")
                        ));
                    }
                    // A01 - Grupo A. Dados da Nota Fiscal eletrônica
                    "infNFe" => {
                        self.nota.infnfe.set_versao(xml.atributo("versao"));
                        if let Some(chave) = xml.atributo("Id").strip_prefix("NFe") {
                            self.nota.set_chnfe(chave);
                        }
                        self.nota.infnfe.set_id(xml.atributo("Id"));
                        self.ler_inf_nfe(xml);
                    }
                    // Grupo ZX. Informações Suplementares da Nota Fiscal
                    "infNFeSupl" => self.ler_inf_nfe_supl(xml),
                    // Nota já assinada: pode ser transmitida sem assinar de novo, como na
                    // contingência (EPEC, off-line), em que o XML transmitido depois tem que ser o
                    // mesmo já emitido.
                    "Signature" if xml.namespace() == "http://www.w3.org/2000/09/xmldsig#" => {
                        self.nota
                            .set_xml_assinado(self.nota.xml_original().to_string());
                        xml.pular();
                    }
                    "protNFe" => {
                        self.nota.set_xml_autorizado(conteudo);
                        self.nota.protnfe.ler_xml(xml);
                    }
                    _ => {}
                }
            }
            xml.avancar();
        }
        if encontrou {
            Ok(())
        } else {
            Err("O XML não contém uma NF-e.".into())
        }
    }

    fn ler_inf_nfe(&mut self, xml: &mut XmlLeitor) {
        // A01 - infNFe
        while !xml.terminou("infNFe") {
            match xml.nome() {
                // Grupo B. Identificação da Nota Fiscal eletrônica
                "ide" => {
                    // B01
                    self.ler_ide(xml);
                }
                // Grupo C. Identificação do Emitente da Nota Fiscal eletrônica
                "emit" => {
                    // C01
                    self.ler_emite(xml);
                }
                // Grupo D. Identificação do Fisco Emitente da NF-e
                "avulsa" => {
                    // D01
                    self.ler_avulsa(xml);
                }
                // Grupo E. Identificação do Destinatário da Nota Fiscal eletrônica
                "dest" => {
                    // E01
                    self.ler_dest(xml);
                }
                // Grupo F. Identificação do Local de Retirada
                "retirada" => {
                    // F01
                    self.ler_retirada(xml);
                }
                // Grupo G. Identificação do Local de Entrega
                "entrega" => {
                    // G01
                    self.ler_entrega(xml);
                }
                // Grupo GA. Autorização para obter XML
                "autXML" => {
                    // G01
                    self.ler_aut_xml(xml);
                }
                // Grupo H. Detalhamento de Produtos e Serviços da NF-e
                "det" => {
                    // H01
                    self.ler_det(xml);
                }
                // Grupo W. Total da NF-e
                "total" => {
                    // W01
                    self.ler_total(xml);
                }
                // Grupo X. Informações do Transporte da NF-e
                "transp" => {
                    // X01
                    self.ler_transp(xml);
                }
                // Grupo Y. Dados da Cobrança
                "cobr" => {
                    // Y01
                    self.ler_cobr(xml);
                }
                // Grupo YA. Informações de Pagamento
                "pag" => {
                    // YA01
                    self.ler_pag(xml);
                }
                // Grupo YB. Informações do Intermediador da Transação
                "infIntermed" => {
                    // YB01
                    self.ler_inf_intermed(xml);
                }
                // Grupo Z. Informações Adicionais da NF-e
                "infAdic" => {
                    // Z01
                    self.ler_inf_adic(xml);
                }
                // Grupo ZA. Informações de Comércio Exterior
                "exporta" => {
                    // ZA01
                    self.ler_exporta(xml);
                }
                // Grupo ZB. Informações de Compras
                "compra" => {
                    // ZB01
                    self.ler_compra(xml);
                }
                // Grupo ZC. Informações do Registro de Aquisição de Cana
                "cana" => {
                    // ZC01
                    self.ler_cana(xml);
                }
                // Grupo ZD. Informações do Responsável Técnico
                "infRespTec" => {
                    // ZD01
                    self.ler_inf_resp_tec(xml);
                }
                // Grupo ZF. Produtos da Agricultura, Pecuária e Produção Florestal
                "agropecuario" => {
                    // ZF01
                    self.ler_agropecuario(xml);
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_ide(&mut self, xml: &mut XmlLeitor) {
        while !xml.terminou("ide") {
            match xml.nome() {
                "cUF" => {
                    if let Some(valor) = xml.valor() {
                        // B02
                        self.nota.infnfe.ide.set_cuf(para_int(&valor));
                    }
                }
                "cNF" => {
                    if let Some(valor) = xml.valor() {
                        // B03
                        self.nota.infnfe.ide.set_cnf(para_int(&valor));
                    }
                }
                "natOp" => {
                    if let Some(valor) = xml.valor() {
                        // B04
                        self.nota.infnfe.ide.set_natop(valor);
                    }
                }
                "mod" => {
                    if let Some(valor) = xml.valor() {
                        // B06
                        self.nota
                            .infnfe
                            .ide
                            .set_mod(str_to_modelo_df(&valor).unwrap_or_default());
                    }
                }
                "serie" => {
                    if let Some(valor) = xml.valor() {
                        // B07
                        self.nota.infnfe.ide.set_serie(para_int(&valor));
                    }
                }
                "nNF" => {
                    if let Some(valor) = xml.valor() {
                        // B08
                        self.nota.infnfe.ide.set_nnf(para_int(&valor));
                    }
                }
                "dhEmi" => {
                    if let Some(valor) = xml.valor() {
                        // B09
                        self.nota.infnfe.ide.set_dhemi(ler_data(&valor));
                    }
                }
                "dhSaiEnt" => {
                    if let Some(valor) = xml.valor() {
                        // B10
                        self.nota.infnfe.ide.set_dhsaient(ler_data(&valor));
                    }
                }
                "dPrevEntrega" => {
                    if let Some(valor) = xml.valor() {
                        // B10a
                        self.nota.infnfe.ide.set_dpreventrega(ler_data(&valor));
                    }
                }
                "tpNF" => {
                    if let Some(valor) = xml.valor() {
                        // B11
                        self.nota.infnfe.ide.set_tpnf(str_to_tp_nf(&valor));
                    }
                }
                "idDest" => {
                    if let Some(valor) = xml.valor() {
                        // B11a
                        self.nota.infnfe.ide.set_iddest(str_to_id_dest(&valor));
                    }
                }
                "cMunFG" => {
                    if let Some(valor) = xml.valor() {
                        // B12
                        self.nota.infnfe.ide.set_cmunfg(para_int(&valor));
                    }
                }
                "tpImp" => {
                    if let Some(valor) = xml.valor() {
                        // B21
                        self.nota.infnfe.ide.set_tpimp(str_to_tp_imp(&valor));
                    }
                }
                "tpEmis" => {
                    if let Some(valor) = xml.valor() {
                        // B22
                        self.nota.infnfe.ide.set_tpemis(str_to_tp_emis(&valor));
                    }
                }
                "cDV" => {
                    if let Some(valor) = xml.valor() {
                        // B23 - esse será gerado novamente caso execute o método gerar
                        self.nota.infnfe.ide.set_cdv(valor);
                    }
                }
                "tpAmb" => {
                    if let Some(valor) = xml.valor() {
                        // B24
                        self.nota.infnfe.ide.set_tpamb(str_to_tp_amb(&valor));
                    }
                }
                "finNFe" => {
                    if let Some(valor) = xml.valor() {
                        // B25
                        self.nota.infnfe.ide.set_finnfe(str_to_fin_nfe(&valor));
                    }
                }
                "indFinal" => {
                    if let Some(valor) = xml.valor() {
                        // B25a
                        self.nota.infnfe.ide.set_indfinal(str_to_ind_final(&valor));
                    }
                }
                "indPres" => {
                    if let Some(valor) = xml.valor() {
                        // B25b
                        self.nota.infnfe.ide.set_indpres(str_to_ind_pres(&valor));
                    }
                }
                "indIntermed" => {
                    if let Some(valor) = xml.valor() {
                        // B25c
                        self.nota
                            .infnfe
                            .ide
                            .set_indintermed(str_to_ind_intermed(&valor));
                    }
                }
                "procEmi" => {
                    if let Some(valor) = xml.valor() {
                        // B26
                        self.nota.infnfe.ide.set_procemi(str_to_proc_emi(&valor));
                    }
                }
                "verProc" => {
                    if let Some(valor) = xml.valor() {
                        // B27
                        self.nota.infnfe.ide.set_verproc(valor);
                    }
                }
                "dhCont" => {
                    if let Some(valor) = xml.valor() {
                        // B28
                        self.nota.infnfe.ide.set_dhcont(ler_data(&valor));
                    }
                }
                "xJust" => {
                    if let Some(valor) = xml.valor() {
                        // B29
                        self.nota.infnfe.ide.set_xjust(valor);
                    }
                }
                // Grupo BA. Documento Fiscal Referenciado
                "NFref" => {
                    // BA01 - NFref
                    self.ler_ide_n_fref(xml);
                }
                "cMunFGIBS" => {
                    if let Some(valor) = xml.valor() {
                        // B12a
                        self.nota.infnfe.ide.set_cmunfgibs(para_int(&valor));
                    }
                }
                "tpNFDebito" => {
                    if let Some(valor) = xml.valor() {
                        // B25.1
                        self.nota
                            .infnfe
                            .ide
                            .set_tpnfdebito(str_to_tp_nf_debito(&valor));
                    }
                }
                "tpNFCredito" => {
                    if let Some(valor) = xml.valor() {
                        // B25.2
                        self.nota
                            .infnfe
                            .ide
                            .set_tpnfcredito(str_to_tp_nf_credito(&valor));
                    }
                }
                "cIndOp" => {
                    if let Some(valor) = xml.valor() {
                        // B25d
                        self.nota.infnfe.ide.set_cindop(valor);
                    }
                }
                // Grupo BB. Compras governamentais
                "gCompraGov" => {
                    // BB01
                    ler_g_compra_gov(xml, &mut self.nota.infnfe.ide.gcompragov);
                }
                // Grupo BC. Notas de antecipação de pagamento
                "gPagAntecipado" => {
                    // BC01
                    ler_g_pag_antecipado(xml, &mut self.nota.infnfe.ide.gpagantecipado);
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_ide_n_fref(&mut self, xml: &mut XmlLeitor) {
        // BA01 - NFref
        while !xml.terminou("NFref") {
            match xml.nome() {
                "refNFe" => {
                    if let Some(valor) = xml.valor() {
                        // BA02
                        self.nota.infnfe.ide.nfref.obj.set_refnfe(valor);
                    }
                }
                "refNFeSig" => {
                    // BA02a
                    self.nota
                        .infnfe
                        .ide
                        .nfref
                        .obj
                        .set_refnfesig(xml.ler_texto());
                }
                "refNF" => {
                    // BA03 - refNF
                    self.ler_ide_n_fref_ref_nf(xml);
                }
                "refNFP" => {
                    // BA10 - refNFP
                    self.ler_ide_n_fref_ref_nfp(xml);
                }
                "refCTe" => {
                    if let Some(valor) = xml.valor() {
                        // BA19
                        self.nota.infnfe.ide.nfref.obj.set_refcte(valor);
                    }
                }
                "refECF" => {
                    // BA20 - refECF
                    self.ler_ide_n_fref_ref_ecf(xml);
                }
                _ => {}
            }
            xml.avancar();
        }
        self.nota.infnfe.ide.nfref.add();
    }

    fn ler_ide_n_fref_ref_nf(&mut self, xml: &mut XmlLeitor) {
        // BA03 - refNF
        while !xml.terminou("refNF") {
            match xml.nome() {
                "cUF" => {
                    if let Some(valor) = xml.valor() {
                        // BA04
                        self.nota
                            .infnfe
                            .ide
                            .nfref
                            .obj
                            .refnf
                            .set_cuf(para_int(&valor));
                    }
                }
                "AAMM" => {
                    if let Some(valor) = xml.valor() {
                        // BA05
                        self.nota.infnfe.ide.nfref.obj.refnf.set_aamm(valor);
                    }
                }
                "CNPJ" => {
                    if let Some(valor) = xml.valor() {
                        // BA06
                        self.nota.infnfe.ide.nfref.obj.refnf.set_cnpj(valor);
                    }
                }
                "mod" => {
                    if let Some(valor) = xml.valor() {
                        // BA07
                        self.nota.infnfe.ide.nfref.obj.refnf.set_mod(valor);
                    }
                }
                "serie" => {
                    if let Some(valor) = xml.valor() {
                        // BA08
                        self.nota
                            .infnfe
                            .ide
                            .nfref
                            .obj
                            .refnf
                            .set_serie(para_int(&valor));
                    }
                }
                "nNF" => {
                    if let Some(valor) = xml.valor() {
                        // BA09
                        self.nota
                            .infnfe
                            .ide
                            .nfref
                            .obj
                            .refnf
                            .set_nnf(para_int(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_ide_n_fref_ref_nfp(&mut self, xml: &mut XmlLeitor) {
        // BA10 - refNFP
        while !xml.terminou("refNFP") {
            match xml.nome() {
                "cUF" => {
                    if let Some(valor) = xml.valor() {
                        // BA11
                        self.nota
                            .infnfe
                            .ide
                            .nfref
                            .obj
                            .refnfp
                            .set_cuf(para_int(&valor));
                    }
                }
                "AAMM" => {
                    if let Some(valor) = xml.valor() {
                        // BA12
                        self.nota.infnfe.ide.nfref.obj.refnfp.set_aamm(valor);
                    }
                }
                "CNPJ" => {
                    if let Some(valor) = xml.valor() {
                        // BA13
                        self.nota.infnfe.ide.nfref.obj.refnfp.set_cnpj(valor);
                    }
                }
                "CPF" => {
                    if let Some(valor) = xml.valor() {
                        // BA14
                        self.nota.infnfe.ide.nfref.obj.refnfp.set_cpf(valor);
                    }
                }
                "IE" => {
                    if let Some(valor) = xml.valor() {
                        // BA15
                        self.nota.infnfe.ide.nfref.obj.refnfp.set_ie(valor);
                    }
                }
                "mod" => {
                    if let Some(valor) = xml.valor() {
                        // BA16
                        self.nota.infnfe.ide.nfref.obj.refnfp.set_mod(valor);
                    }
                }
                "serie" => {
                    if let Some(valor) = xml.valor() {
                        // BA17
                        self.nota
                            .infnfe
                            .ide
                            .nfref
                            .obj
                            .refnfp
                            .set_serie(para_int(&valor));
                    }
                }
                "nNF" => {
                    if let Some(valor) = xml.valor() {
                        // BA18
                        self.nota
                            .infnfe
                            .ide
                            .nfref
                            .obj
                            .refnfp
                            .set_nnf(para_int(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_ide_n_fref_ref_ecf(&mut self, xml: &mut XmlLeitor) {
        // BA20 - refECF
        while !xml.terminou("refECF") {
            match xml.nome() {
                "mod" => {
                    if let Some(valor) = xml.valor() {
                        // BA21
                        self.nota.infnfe.ide.nfref.obj.refecf.set_mod(valor);
                    }
                }
                "nECF" => {
                    if let Some(valor) = xml.valor() {
                        // BA22
                        self.nota.infnfe.ide.nfref.obj.refecf.set_necf(valor);
                    }
                }
                "nCOO" => {
                    if let Some(valor) = xml.valor() {
                        // BA23
                        self.nota.infnfe.ide.nfref.obj.refecf.set_ncoo(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_emite(&mut self, xml: &mut XmlLeitor) {
        // C01 - emit
        while !xml.terminou("emit") {
            match xml.nome() {
                "CNPJ" => {
                    if let Some(valor) = xml.valor() {
                        // C02
                        self.nota.infnfe.emit.set_cnpj(valor);
                    }
                }
                "CPF" => {
                    if let Some(valor) = xml.valor() {
                        // C02a
                        self.nota.infnfe.emit.set_cpf(valor);
                    }
                }
                "xNome" => {
                    if let Some(valor) = xml.valor() {
                        // C03
                        self.nota.infnfe.emit.set_xnome(valor);
                    }
                }
                "xFant" => {
                    if let Some(valor) = xml.valor() {
                        // C04
                        self.nota.infnfe.emit.set_xfant(valor);
                    }
                }
                // Endereço do emitente
                "enderEmit" => {
                    // C05
                    self.ler_emite_ender_emit(xml);
                }
                "IE" => {
                    if let Some(valor) = xml.valor() {
                        // C17
                        self.nota.infnfe.emit.set_ie(valor);
                    }
                }
                "IEST" => {
                    if let Some(valor) = xml.valor() {
                        // C18
                        self.nota.infnfe.emit.set_iest(valor);
                    }
                }
                "IM" => {
                    if let Some(valor) = xml.valor() {
                        // C19
                        self.nota.infnfe.emit.set_im(valor);
                    }
                }
                "CNAE" => {
                    if let Some(valor) = xml.valor() {
                        // C20
                        self.nota.infnfe.emit.set_cnae(valor);
                    }
                }
                "CRT" => {
                    if let Some(valor) = xml.valor() {
                        // C21
                        self.nota.infnfe.emit.set_crt(str_to_crt(&valor));
                    }
                }
                "tpRegimeIBSCBS" => {
                    if let Some(valor) = xml.valor() {
                        // C21a
                        self.nota
                            .infnfe
                            .emit
                            .set_tpregimeibscbs(str_to_tp_regime_ibscbs(&valor));
                    }
                }
                "ISUFEmit" => {
                    if let Some(valor) = xml.valor() {
                        // C22
                        self.nota.infnfe.emit.set_isufemit(valor);
                    }
                }
                "gIdentificacaoAdicional" => {
                    // C23
                    ler_g_identificacao_adicional(
                        xml,
                        &mut self.nota.infnfe.emit.gidentificacaoadicional,
                    );
                }
                "gContranotaPR" => {
                    // C26
                    ler_g_contranota_pr(xml, &mut self.nota.infnfe.emit.gcontranotapr);
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_emite_ender_emit(&mut self, xml: &mut XmlLeitor) {
        // C05 - enderEmit
        while !xml.terminou("enderEmit") {
            match xml.nome() {
                "xLgr" => {
                    if let Some(valor) = xml.valor() {
                        // C06
                        self.nota.infnfe.emit.enderemit.set_xlgr(valor);
                    }
                }
                "nro" => {
                    if let Some(valor) = xml.valor() {
                        // C07
                        self.nota.infnfe.emit.enderemit.set_nrotexto(valor);
                    }
                }
                "xCpl" => {
                    if let Some(valor) = xml.valor() {
                        // C08
                        self.nota.infnfe.emit.enderemit.set_xcpl(valor);
                    }
                }
                "xBairro" => {
                    if let Some(valor) = xml.valor() {
                        // C09
                        self.nota.infnfe.emit.enderemit.set_xbairro(valor);
                    }
                }
                "cMun" => {
                    if let Some(valor) = xml.valor() {
                        // C10
                        self.nota.infnfe.emit.enderemit.set_cmun(para_int(&valor));
                    }
                }
                "xMun" => {
                    if let Some(valor) = xml.valor() {
                        // C11
                        self.nota.infnfe.emit.enderemit.set_xmun(valor);
                    }
                }
                "UF" => {
                    if let Some(valor) = xml.valor() {
                        // C12
                        self.nota.infnfe.emit.enderemit.set_uf(valor);
                    }
                }
                "CEP" => {
                    if let Some(valor) = xml.valor() {
                        // C13
                        self.nota.infnfe.emit.enderemit.set_cep(para_int(&valor));
                    }
                }
                "cPais" => {
                    if let Some(valor) = xml.valor() {
                        // C14
                        self.nota.infnfe.emit.enderemit.set_cpais(para_int(&valor));
                    }
                }
                "xPais" => {
                    if let Some(valor) = xml.valor() {
                        // C15
                        self.nota.infnfe.emit.enderemit.set_xpais(valor);
                    }
                }
                "fone" => {
                    if let Some(valor) = xml.valor() {
                        // C16
                        self.nota.infnfe.emit.enderemit.set_fone(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_avulsa(&mut self, xml: &mut XmlLeitor) {
        // D01 - avulsa
        while !xml.terminou("avulsa") {
            match xml.nome() {
                "CNPJ" => {
                    if let Some(valor) = xml.valor() {
                        // D02
                        self.nota.infnfe.avulsa.set_cnpj(valor);
                    }
                }
                "xOrgao" => {
                    if let Some(valor) = xml.valor() {
                        // D03
                        self.nota.infnfe.avulsa.set_xorgao(valor);
                    }
                }
                "matr" => {
                    if let Some(valor) = xml.valor() {
                        // D04
                        self.nota.infnfe.avulsa.set_matr(valor);
                    }
                }
                "xAgente" => {
                    if let Some(valor) = xml.valor() {
                        // D05
                        self.nota.infnfe.avulsa.set_xagente(valor);
                    }
                }
                "fone" => {
                    if let Some(valor) = xml.valor() {
                        // D06
                        self.nota.infnfe.avulsa.set_fone(valor);
                    }
                }
                "UF" => {
                    if let Some(valor) = xml.valor() {
                        // D07
                        self.nota.infnfe.avulsa.set_uf(valor);
                    }
                }
                "nDAR" => {
                    if let Some(valor) = xml.valor() {
                        // D08
                        self.nota.infnfe.avulsa.set_ndar(valor);
                    }
                }
                "dEmi" => {
                    if let Some(valor) = xml.valor() {
                        // D09
                        self.nota.infnfe.avulsa.set_demi(ler_data(&valor));
                    }
                }
                "vDAR" => {
                    if let Some(valor) = xml.valor() {
                        // D010
                        self.nota.infnfe.avulsa.set_vdar(para_f64(&valor));
                    }
                }
                "repEmi" => {
                    if let Some(valor) = xml.valor() {
                        // D011
                        self.nota.infnfe.avulsa.set_repemi(valor);
                    }
                }
                "dPag" => {
                    if let Some(valor) = xml.valor() {
                        // D012
                        self.nota.infnfe.avulsa.set_dpag(ler_data(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_dest(&mut self, xml: &mut XmlLeitor) {
        let mut valor;
        // E01 - dest
        while !xml.terminou("dest") {
            match xml.nome() {
                "CNPJ" => {
                    if let Some(valor) = xml.valor() {
                        // E02
                        self.nota.infnfe.dest.set_cnpj(valor);
                    }
                }
                "CPF" => {
                    if let Some(valor) = xml.valor() {
                        // E03
                        self.nota.infnfe.dest.set_cpf(valor);
                    }
                }
                "idEstrangeiro" => {
                    // E03a
                    valor = xml.ler_texto();
                    self.nota.infnfe.dest.set_idestrangeiro(valor);
                }
                "xNome" => {
                    if let Some(valor) = xml.valor() {
                        // E04
                        self.nota.infnfe.dest.set_xnome(valor);
                    }
                }
                "enderDest" => {
                    // E05 - Grupo Endereço do Destinatário da NF-e
                    self.ler_dest_ender_dest(xml);
                }
                "indIEDest" => {
                    if let Some(valor) = xml.valor() {
                        // E16a
                        self.nota
                            .infnfe
                            .dest
                            .set_indiedest(str_to_ind_ie_dest(&valor));
                    }
                }
                "IE" => {
                    if let Some(valor) = xml.valor() {
                        // E17
                        self.nota.infnfe.dest.set_ie(valor);
                    }
                }
                "ISUF" => {
                    if let Some(valor) = xml.valor() {
                        // E18
                        self.nota.infnfe.dest.set_isuf(valor);
                    }
                }
                "IM" => {
                    if let Some(valor) = xml.valor() {
                        // E18a
                        self.nota.infnfe.dest.set_im(valor);
                    }
                }
                "email" => {
                    if let Some(valor) = xml.valor() {
                        // E19
                        self.nota.infnfe.dest.set_email(valor);
                    }
                }
                "cCIBObra" => {
                    if let Some(valor) = xml.valor() {
                        // E20
                        self.nota.infnfe.dest.set_ccibobra(valor);
                    }
                }
                "gIdentificacaoAdicional" => {
                    // E21
                    ler_g_identificacao_adicional(
                        xml,
                        &mut self.nota.infnfe.dest.gidentificacaoadicional,
                    );
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_dest_ender_dest(&mut self, xml: &mut XmlLeitor) {
        // enderDest - E05
        while !xml.terminou("enderDest") {
            match xml.nome() {
                "xLgr" => {
                    if let Some(valor) = xml.valor() {
                        // E06
                        self.nota.infnfe.dest.enderdest.set_xlgr(valor);
                    }
                }
                "nro" => {
                    if let Some(valor) = xml.valor() {
                        // E07
                        self.nota.infnfe.dest.enderdest.set_nrotexto(valor);
                    }
                }
                "xCpl" => {
                    if let Some(valor) = xml.valor() {
                        // E08
                        self.nota.infnfe.dest.enderdest.set_xcpl(valor);
                    }
                }
                "xBairro" => {
                    if let Some(valor) = xml.valor() {
                        // E09
                        self.nota.infnfe.dest.enderdest.set_xbairro(valor);
                    }
                }
                "cMun" => {
                    if let Some(valor) = xml.valor() {
                        // E10
                        self.nota.infnfe.dest.enderdest.set_cmun(para_int(&valor));
                    }
                }
                "xMun" => {
                    if let Some(valor) = xml.valor() {
                        // E11
                        self.nota.infnfe.dest.enderdest.set_xmun(valor);
                    }
                }
                "UF" => {
                    if let Some(valor) = xml.valor() {
                        // E12
                        self.nota.infnfe.dest.enderdest.set_uf(valor);
                    }
                }
                "CEP" => {
                    if let Some(valor) = xml.valor() {
                        // E13
                        self.nota.infnfe.dest.enderdest.set_cep(para_int(&valor));
                    }
                }
                "cPais" => {
                    if let Some(valor) = xml.valor() {
                        // E14
                        self.nota.infnfe.dest.enderdest.set_cpais(para_int(&valor));
                    }
                }
                "xPais" => {
                    if let Some(valor) = xml.valor() {
                        // E15
                        self.nota.infnfe.dest.enderdest.set_xpais(valor);
                    }
                }
                "fone" => {
                    if let Some(valor) = xml.valor() {
                        // E16
                        self.nota.infnfe.dest.enderdest.set_fone(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_retirada(&mut self, xml: &mut XmlLeitor) {
        // retirada - F01
        while !xml.terminou("retirada") {
            match xml.nome() {
                "CNPJ" => {
                    if let Some(valor) = xml.valor() {
                        // F02
                        self.nota.infnfe.retirada.set_cnpj(valor);
                    }
                }
                "CPF" => {
                    if let Some(valor) = xml.valor() {
                        // F02a
                        self.nota.infnfe.retirada.set_cpf(valor);
                    }
                }
                "xNome" => {
                    if let Some(valor) = xml.valor() {
                        // F02b
                        self.nota.infnfe.retirada.set_xnome(valor);
                    }
                }
                "xLgr" => {
                    if let Some(valor) = xml.valor() {
                        // F02b
                        self.nota.infnfe.retirada.set_xlgr(valor);
                    }
                }
                "nro" => {
                    if let Some(valor) = xml.valor() {
                        // F04
                        self.nota.infnfe.retirada.set_nrotexto(valor);
                    }
                }
                "xCpl" => {
                    if let Some(valor) = xml.valor() {
                        // F05
                        self.nota.infnfe.retirada.set_xcpl(valor);
                    }
                }
                "xBairro" => {
                    if let Some(valor) = xml.valor() {
                        // F06
                        self.nota.infnfe.retirada.set_xbairro(valor);
                    }
                }
                "cMun" => {
                    if let Some(valor) = xml.valor() {
                        // F07
                        self.nota.infnfe.retirada.set_cmun(para_int(&valor));
                    }
                }
                "xMun" => {
                    if let Some(valor) = xml.valor() {
                        // F08
                        self.nota.infnfe.retirada.set_xmun(valor);
                    }
                }
                "UF" => {
                    if let Some(valor) = xml.valor() {
                        // F09
                        self.nota.infnfe.retirada.set_uf(valor);
                    }
                }
                "CEP" => {
                    if let Some(valor) = xml.valor() {
                        // F10
                        self.nota.infnfe.retirada.set_cep(para_int(&valor));
                    }
                }
                "cPais" => {
                    if let Some(valor) = xml.valor() {
                        // F11
                        self.nota.infnfe.retirada.set_cpais(para_int(&valor));
                    }
                }
                "xPais" => {
                    if let Some(valor) = xml.valor() {
                        // F12
                        self.nota.infnfe.retirada.set_xpais(valor);
                    }
                }
                "fone" => {
                    if let Some(valor) = xml.valor() {
                        // F13
                        self.nota.infnfe.retirada.set_fone(valor);
                    }
                }
                "email" => {
                    if let Some(valor) = xml.valor() {
                        // F14
                        self.nota.infnfe.retirada.set_email(valor);
                    }
                }
                "IE" => {
                    if let Some(valor) = xml.valor() {
                        // F15
                        self.nota.infnfe.retirada.set_ie(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_entrega(&mut self, xml: &mut XmlLeitor) {
        // entrega - G01
        while !xml.terminou("entrega") {
            match xml.nome() {
                "CNPJ" => {
                    if let Some(valor) = xml.valor() {
                        // G02
                        self.nota.infnfe.entrega.set_cnpj(valor);
                    }
                }
                "CPF" => {
                    if let Some(valor) = xml.valor() {
                        // G02a
                        self.nota.infnfe.entrega.set_cpf(valor);
                    }
                }
                "xNome" => {
                    if let Some(valor) = xml.valor() {
                        // G02b
                        self.nota.infnfe.entrega.set_xnome(valor);
                    }
                }
                "xLgr" => {
                    if let Some(valor) = xml.valor() {
                        // G03
                        self.nota.infnfe.entrega.set_xlgr(valor);
                    }
                }
                "nro" => {
                    if let Some(valor) = xml.valor() {
                        // G04
                        self.nota.infnfe.entrega.set_nrotexto(valor);
                    }
                }
                "xCpl" => {
                    if let Some(valor) = xml.valor() {
                        // G05
                        self.nota.infnfe.entrega.set_xcpl(valor);
                    }
                }
                "xBairro" => {
                    if let Some(valor) = xml.valor() {
                        // G06
                        self.nota.infnfe.entrega.set_xbairro(valor);
                    }
                }
                "cMun" => {
                    if let Some(valor) = xml.valor() {
                        // G07
                        self.nota.infnfe.entrega.set_cmun(para_int(&valor));
                    }
                }
                "xMun" => {
                    if let Some(valor) = xml.valor() {
                        // G08
                        self.nota.infnfe.entrega.set_xmun(valor);
                    }
                }
                "UF" => {
                    if let Some(valor) = xml.valor() {
                        // G09
                        self.nota.infnfe.entrega.set_uf(valor);
                    }
                }
                "CEP" => {
                    if let Some(valor) = xml.valor() {
                        // G10
                        self.nota.infnfe.entrega.set_cep(para_int(&valor));
                    }
                }
                "cPais" => {
                    if let Some(valor) = xml.valor() {
                        // G11
                        self.nota.infnfe.entrega.set_cpais(para_int(&valor));
                    }
                }
                "xPais" => {
                    if let Some(valor) = xml.valor() {
                        // G12
                        self.nota.infnfe.entrega.set_xpais(valor);
                    }
                }
                "fone" => {
                    if let Some(valor) = xml.valor() {
                        // G13
                        self.nota.infnfe.entrega.set_fone(valor);
                    }
                }
                "email" => {
                    if let Some(valor) = xml.valor() {
                        // G14
                        self.nota.infnfe.entrega.set_email(valor);
                    }
                }
                "IE" => {
                    if let Some(valor) = xml.valor() {
                        // G15
                        self.nota.infnfe.entrega.set_ie(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_aut_xml(&mut self, xml: &mut XmlLeitor) {
        // autXML - GA01
        while !xml.terminou("autXML") {
            match xml.nome() {
                "CNPJ" => {
                    if let Some(valor) = xml.valor() {
                        // GA02
                        self.nota.infnfe.autxml.obj.set_cnpj(valor);
                    }
                }
                "CPF" => {
                    if let Some(valor) = xml.valor() {
                        // GA03
                        self.nota.infnfe.autxml.obj.set_cpf(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
        self.nota.infnfe.autxml.add();
    }

    fn ler_det(&mut self, xml: &mut XmlLeitor) {
        let mut valor;
        // det - H01
        while !xml.terminou("det") {
            if xml.tem_atributo("nItem") {
                // H02 - esse campo fica dentro da classe prod, mas no xml fica em det
                valor = xml.atributo("nItem");
                if !valor.is_empty() {
                    self.nota.infnfe.det.obj.prod.set_nitem(para_int(&valor));
                }
            }
            match xml.nome() {
                // Grupo I. Produtos e Serviços da NF-e
                "prod" => {
                    // I01
                    self.ler_prod(xml);
                }
                // Grupo M. Tributos incidentes no Produto ou Serviço
                "imposto" => {
                    // M01
                    self.ler_imposto(xml);
                }
                // Grupo UA. Tributos Devolvidos (para o item da NF-e)
                "impostoDevol" => {
                    // UA01
                    self.ler_imposto_devol(xml);
                }
                "infAdProd" => {
                    if let Some(valor) = xml.valor() {
                        // V01
                        self.nota.infnfe.det.obj.set_infadprod(valor);
                    }
                }
                // Grupo VA. Observações de uso livre (para o item da NF-e)
                "obsItem" => {
                    // UA01
                    self.ler_obs_item(xml);
                }
                // Grupo VB. Total do item
                "vItem" => {
                    if let Some(valor) = xml.valor() {
                        // VB01
                        self.nota.infnfe.det.obj.set_vitem(para_f64(&valor));
                    }
                }
                // Grupo VC. Referenciamento de item de outro DF-e
                "DFeReferenciado" => {
                    // VC01
                    ler_dfe_referenciado(xml, &mut self.nota.infnfe.det.obj.dfereferenciado.obj);
                    self.nota.infnfe.det.obj.dfereferenciado.add();
                }
                // Grupo VD. Notas de antecipação de pagamento
                "gPagAntecipado" => {
                    // VD01
                    ler_g_pag_antecipado(xml, &mut self.nota.infnfe.det.obj.gpagantecipado);
                }
                _ => {}
            }
            xml.avancar();
        }
        self.nota.infnfe.det.add();
    }

    fn ler_prod(&mut self, xml: &mut XmlLeitor) {
        // prod - I01
        while !xml.terminou("prod") {
            match xml.nome() {
                "cProd" => {
                    if let Some(valor) = xml.valor() {
                        // I02
                        self.nota.infnfe.det.obj.prod.set_cprod(valor);
                    }
                }
                "cEAN" => {
                    if let Some(valor) = xml.valor() {
                        // I03
                        self.nota.infnfe.det.obj.prod.set_cean(valor);
                    }
                }
                "cBarra" => {
                    if let Some(valor) = xml.valor() {
                        // I03a
                        self.nota.infnfe.det.obj.prod.set_cbarra(valor);
                    }
                }
                "xProd" => {
                    if let Some(valor) = xml.valor() {
                        // I04
                        self.nota.infnfe.det.obj.prod.set_xprod(valor);
                    }
                }
                "NCM" => {
                    if let Some(valor) = xml.valor() {
                        // I05
                        self.nota.infnfe.det.obj.prod.set_ncm(valor);
                    }
                }
                "NVE" => {
                    if let Some(valor) = xml.valor() {
                        // I05a
                        self.nota.infnfe.det.obj.prod.add_nve(valor);
                    }
                }
                "CEST" => {
                    if let Some(valor) = xml.valor() {
                        // I05c
                        self.nota.infnfe.det.obj.prod.set_cest(valor);
                    }
                }
                "indEscala" => {
                    if let Some(valor) = xml.valor() {
                        // I05d
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .set_indescala(str_to_ind_escala(&valor));
                    }
                }
                "CNPJFab" => {
                    if let Some(valor) = xml.valor() {
                        // I05e
                        self.nota.infnfe.det.obj.prod.set_cnpjfab(valor);
                    }
                }
                "cBenef" => {
                    if let Some(valor) = xml.valor() {
                        // I05f
                        self.nota.infnfe.det.obj.prod.set_cbenef(valor);
                    }
                }
                "gCred" => {
                    // I05g
                    self.ler_prod_g_cred(xml);
                }
                "tpCredPresIBSZFM" => {
                    if let Some(valor) = xml.valor() {
                        // I05k
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .set_tpcredpresibszfm(str_to_tp_cred_pres_ibs_zfm(&valor));
                    }
                }
                "EXTIPI" => {
                    if let Some(valor) = xml.valor() {
                        // I06
                        self.nota.infnfe.det.obj.prod.set_extipi(valor);
                    }
                }
                "nDPI" => {
                    if let Some(valor) = xml.valor() {
                        // I07
                        self.nota.infnfe.det.obj.prod.set_ndpi(valor);
                    }
                }
                "CFOP" => {
                    if let Some(valor) = xml.valor() {
                        // I08
                        self.nota.infnfe.det.obj.prod.set_cfop(valor);
                    }
                }
                "uCom" => {
                    if let Some(valor) = xml.valor() {
                        // I09
                        self.nota.infnfe.det.obj.prod.set_ucom(valor);
                    }
                }
                "qCom" => {
                    if let Some(valor) = xml.valor() {
                        // I10
                        self.nota.infnfe.det.obj.prod.set_qcom(para_f64(&valor));
                    }
                }
                "vUnCom" => {
                    if let Some(valor) = xml.valor() {
                        // I10a
                        self.nota.infnfe.det.obj.prod.set_vuncom(para_f64(&valor));
                    }
                }
                "vProd" => {
                    if let Some(valor) = xml.valor() {
                        // I11
                        self.nota.infnfe.det.obj.prod.set_vprod(para_f64(&valor));
                    }
                }
                "vUnComLiq" => {
                    if let Some(valor) = xml.valor() {
                        // I11b
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .set_vuncomliq(para_f64(&valor));
                    }
                }
                "vProdLiq" => {
                    if let Some(valor) = xml.valor() {
                        // I11c
                        self.nota.infnfe.det.obj.prod.set_vprodliq(para_f64(&valor));
                    }
                }
                "cEANTrib" => {
                    if let Some(valor) = xml.valor() {
                        // I12
                        self.nota.infnfe.det.obj.prod.set_ceantrib(valor);
                    }
                }
                "cBarraTrib" => {
                    if let Some(valor) = xml.valor() {
                        // I12a
                        self.nota.infnfe.det.obj.prod.set_cbarratrib(valor);
                    }
                }
                "uTrib" => {
                    if let Some(valor) = xml.valor() {
                        // I13
                        self.nota.infnfe.det.obj.prod.set_utrib(valor);
                    }
                }
                "qTrib" => {
                    if let Some(valor) = xml.valor() {
                        // I14
                        self.nota.infnfe.det.obj.prod.set_qtrib(para_f64(&valor));
                    }
                }
                "vUnTrib" => {
                    if let Some(valor) = xml.valor() {
                        // I14a
                        self.nota.infnfe.det.obj.prod.set_vuntrib(para_f64(&valor));
                    }
                }
                "vFrete" => {
                    if let Some(valor) = xml.valor() {
                        // I15
                        self.nota.infnfe.det.obj.prod.set_vfrete(para_f64(&valor));
                    }
                }
                "vSeg" => {
                    if let Some(valor) = xml.valor() {
                        // I16
                        self.nota.infnfe.det.obj.prod.set_vseg(para_f64(&valor));
                    }
                }
                "vDesc" => {
                    if let Some(valor) = xml.valor() {
                        // I17
                        self.nota.infnfe.det.obj.prod.set_vdesc(para_f64(&valor));
                    }
                }
                "vOutro" => {
                    if let Some(valor) = xml.valor() {
                        // I17a
                        self.nota.infnfe.det.obj.prod.set_voutro(para_f64(&valor));
                    }
                }
                "indTot" => {
                    if let Some(valor) = xml.valor() {
                        // I17b
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .set_indtot(str_to_ind_tot(&valor));
                    }
                }
                "cAtivSN" => {
                    if let Some(valor) = xml.valor() {
                        // I17d
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .set_cativsn(str_to_c_ativ_sn(&valor));
                    }
                }
                "indBemMovelUsado" => {
                    if let Some(valor) = xml.valor() {
                        // I17c
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .set_indbemmovelusado(str_to_ind_bem_movel_usado(&valor));
                    }
                }
                // Grupo I01. Produtos e Serviços / Declaração de Importação
                "DI" => {
                    // I18
                    self.ler_di(xml);
                }
                // Grupo I03. Produtos e Serviços / Grupo de Exportação
                "detExport" => {
                    // I50
                    self.ler_det_export(xml);
                }
                // Grupo I05. Produtos e Serviços / Pedido de Compra
                "xPed" => {
                    if let Some(valor) = xml.valor() {
                        // I60
                        self.nota.infnfe.det.obj.prod.set_xped(valor);
                    }
                }
                "nItemPed" => {
                    if let Some(valor) = xml.valor() {
                        // I61
                        self.nota.infnfe.det.obj.prod.set_nitemped(para_int(&valor));
                    }
                }
                // Grupo I07. Produtos e Serviços / Grupo Diversos
                "nFCI" => {
                    if let Some(valor) = xml.valor() {
                        // I70
                        self.nota.infnfe.det.obj.prod.set_nfci(valor);
                    }
                }
                // Grupo I80. Rastreabilidade de produto
                "rastro" => {
                    // I70
                    self.ler_rastro(xml);
                }
                // Grupo J. Produto Específico
                // I90 -x- Sequência XML
                // Grupo JA. Detalhamento Específico de Veículos novos
                "veicProd" => {
                    // J01
                    self.ler_veic_prod(xml);
                }
                // Grupo K. Detalhamento Específico de Medicamento e de matérias-primas farmacêuticas
                "med" => {
                    // K01
                    self.ler_med(xml);
                }
                // Grupo L. Detalhamento Específico de Armamentos
                "arma" => {
                    // L01
                    self.ler_arma(xml);
                }
                // Grupo LA. Detalhamento Específico de Combustíveis
                "comb" => {
                    // LA01
                    self.ler_comb(xml);
                }
                // Grupo LB. Detalhamento Específico para Operação com Papel Imune
                "nRECOPI" => {
                    if let Some(valor) = xml.valor() {
                        // I70
                        self.nota.infnfe.det.obj.prod.set_nrecopi(valor);
                    }
                }
                // Grupo LC. Identificação do Produto
                "identProd" => {
                    // LC01
                    ler_ident_prod(xml, &mut self.nota.infnfe.det.obj.prod.identprod);
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_prod_g_cred(&mut self, xml: &mut XmlLeitor) {
        let creditos = &mut self.nota.infnfe.det.obj.prod.gcred;
        while xml.proximo_inicio() {
            match xml.nome() {
                "cCredPresumido" => {
                    creditos.obj.set_ccredpresumido(xml.ler_texto());
                }
                "pCredPresumido" => {
                    creditos.obj.set_pcredpresumido(para_f64(&xml.ler_texto()));
                }
                "vCredPresumido" => {
                    creditos.obj.set_vcredpresumido(para_f64(&xml.ler_texto()));
                }
                _ => {
                    xml.pular();
                }
            }
        }
        creditos.add();
    }

    fn ler_di(&mut self, xml: &mut XmlLeitor) {
        // DI - I18
        while !xml.terminou("DI") {
            match xml.nome() {
                "nDI" => {
                    if let Some(valor) = xml.valor() {
                        // I19
                        self.nota.infnfe.det.obj.prod.di.obj.set_ndi(valor);
                    }
                }
                "dDI" => {
                    if let Some(valor) = xml.valor() {
                        // I20
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .di
                            .obj
                            .set_ddi(ler_data(&valor));
                    }
                }
                "xLocDesemb" => {
                    if let Some(valor) = xml.valor() {
                        // I21
                        self.nota.infnfe.det.obj.prod.di.obj.set_xlocdesemb(valor);
                    }
                }
                "UFDesemb" => {
                    if let Some(valor) = xml.valor() {
                        // I22
                        self.nota.infnfe.det.obj.prod.di.obj.set_ufdesemb(valor);
                    }
                }
                "dDesemb" => {
                    if let Some(valor) = xml.valor() {
                        // I23
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .di
                            .obj
                            .set_ddesemb(ler_data(&valor));
                    }
                }
                "tpViaTransp" => {
                    if let Some(valor) = xml.valor() {
                        // I24
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .di
                            .obj
                            .set_tpviatransp(str_to_tp_via_transp(&valor));
                    }
                }
                "vAFRMM" => {
                    if let Some(valor) = xml.valor() {
                        // I23b
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .di
                            .obj
                            .set_vafrmm(para_f64(&valor));
                    }
                }
                "tpIntermedio" => {
                    if let Some(valor) = xml.valor() {
                        // I23c
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .di
                            .obj
                            .set_tpintermedio(str_to_tp_intermedio(&valor));
                    }
                }
                "CPF" => {
                    if let Some(valor) = xml.valor() {
                        self.nota.infnfe.det.obj.prod.di.obj.set_cpf(valor);
                    }
                }
                "CNPJ" => {
                    if let Some(valor) = xml.valor() {
                        // I23d
                        self.nota.infnfe.det.obj.prod.di.obj.set_cnpj(valor);
                    }
                }
                "UFTerceiro" => {
                    if let Some(valor) = xml.valor() {
                        // I23e
                        self.nota.infnfe.det.obj.prod.di.obj.set_ufterceiro(valor);
                    }
                }
                "cExportador" => {
                    if let Some(valor) = xml.valor() {
                        // I24
                        self.nota.infnfe.det.obj.prod.di.obj.set_cexportador(valor);
                    }
                }
                // Grupo Adições - adi
                "adi" => {
                    // I25
                    self.ler_di_adi(xml);
                }
                _ => {}
            }
            xml.avancar();
        }
        self.nota.infnfe.det.obj.prod.di.add();
    }

    fn ler_di_adi(&mut self, xml: &mut XmlLeitor) {
        // adi - I25
        while !xml.terminou("adi") {
            match xml.nome() {
                "nAdicao" => {
                    if let Some(valor) = xml.valor() {
                        // I26
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .di
                            .obj
                            .adi
                            .obj
                            .set_nadicao(para_int(&valor));
                    }
                }
                "nSeqAdic" => {
                    if let Some(valor) = xml.valor() {
                        // I27
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .di
                            .obj
                            .adi
                            .obj
                            .set_nseqadic(para_int(&valor));
                    }
                }
                "cFabricante" => {
                    if let Some(valor) = xml.valor() {
                        // I28
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .di
                            .obj
                            .adi
                            .obj
                            .set_cfabricante(valor);
                    }
                }
                "vDescDI" => {
                    if let Some(valor) = xml.valor() {
                        // I29
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .di
                            .obj
                            .adi
                            .obj
                            .set_vdescdi(para_f64(&valor));
                    }
                }
                "nDraw" => {
                    if let Some(valor) = xml.valor() {
                        // I29
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .di
                            .obj
                            .adi
                            .obj
                            .set_ndraw(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
        self.nota.infnfe.det.obj.prod.di.obj.adi.add();
    }

    fn ler_det_export(&mut self, xml: &mut XmlLeitor) {
        // detExport - I50
        while !xml.terminou("detExport") {
            match xml.nome() {
                "nDraw" => {
                    if let Some(valor) = xml.valor() {
                        // I51
                        self.nota.infnfe.det.obj.prod.detexport.obj.set_ndraw(valor);
                    }
                }
                // Grupo sobre exportação indireta
                "exportInd" => {
                    // I52
                    self.ler_det_export_export_ind(xml);
                }
                _ => {}
            }
            xml.avancar();
        }
        self.nota.infnfe.det.obj.prod.detexport.add();
    }

    fn ler_det_export_export_ind(&mut self, xml: &mut XmlLeitor) {
        // exportInd - I52
        while !xml.terminou("exportInd") {
            match xml.nome() {
                "nRE" => {
                    if let Some(valor) = xml.valor() {
                        // I53
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .detexport
                            .obj
                            .exportind
                            .set_nre(valor);
                    }
                }
                "chNFe" => {
                    if let Some(valor) = xml.valor() {
                        // I54
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .detexport
                            .obj
                            .exportind
                            .set_chnfe(valor);
                    }
                }
                "qExport" => {
                    if let Some(valor) = xml.valor() {
                        // I55
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .detexport
                            .obj
                            .exportind
                            .set_qexport(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_rastro(&mut self, xml: &mut XmlLeitor) {
        // rastro - I80
        while !xml.terminou("rastro") {
            match xml.nome() {
                "nLote" => {
                    if let Some(valor) = xml.valor() {
                        // I81
                        self.nota.infnfe.det.obj.prod.rastro.obj.set_nlote(valor);
                    }
                }
                "qLote" => {
                    if let Some(valor) = xml.valor() {
                        // I82
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .rastro
                            .obj
                            .set_qlote(para_f64(&valor));
                    }
                }
                "dFab" => {
                    if let Some(valor) = xml.valor() {
                        // I83
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .rastro
                            .obj
                            .set_dfab(ler_data(&valor));
                    }
                }
                "dVal" => {
                    if let Some(valor) = xml.valor() {
                        // I84
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .rastro
                            .obj
                            .set_dval(ler_data(&valor));
                    }
                }
                "cAgreg" => {
                    if let Some(valor) = xml.valor() {
                        // I85
                        self.nota.infnfe.det.obj.prod.rastro.obj.set_cagreg(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
        self.nota.infnfe.det.obj.prod.rastro.add();
    }

    fn ler_veic_prod(&mut self, xml: &mut XmlLeitor) {
        // veicProd - J01
        while !xml.terminou("veicProd") {
            match xml.nome() {
                "tpOp" => {
                    if let Some(valor) = xml.valor() {
                        // J02
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .veicprod
                            .set_tpop(str_to_tp_op(&valor));
                    }
                }
                "chassi" => {
                    if let Some(valor) = xml.valor() {
                        // J03
                        self.nota.infnfe.det.obj.prod.veicprod.set_chassi(valor);
                    }
                }
                "cCor" => {
                    if let Some(valor) = xml.valor() {
                        // J04
                        self.nota.infnfe.det.obj.prod.veicprod.set_ccor(valor);
                    }
                }
                "xCor" => {
                    if let Some(valor) = xml.valor() {
                        // J05
                        self.nota.infnfe.det.obj.prod.veicprod.set_xcor(valor);
                    }
                }
                "pot" => {
                    if let Some(valor) = xml.valor() {
                        // J06
                        self.nota.infnfe.det.obj.prod.veicprod.set_pot(valor);
                    }
                }
                "cilin" => {
                    if let Some(valor) = xml.valor() {
                        // J07
                        self.nota.infnfe.det.obj.prod.veicprod.set_cilin(valor);
                    }
                }
                "pesoL" => {
                    if let Some(valor) = xml.valor() {
                        // J08
                        self.nota.infnfe.det.obj.prod.veicprod.set_pesol(valor);
                    }
                }
                "pesoB" => {
                    if let Some(valor) = xml.valor() {
                        // J09
                        self.nota.infnfe.det.obj.prod.veicprod.set_pesob(valor);
                    }
                }
                "nSerie" => {
                    if let Some(valor) = xml.valor() {
                        // J10
                        self.nota.infnfe.det.obj.prod.veicprod.set_nserie(valor);
                    }
                }
                "tpComb" => {
                    if let Some(valor) = xml.valor() {
                        // J11
                        self.nota.infnfe.det.obj.prod.veicprod.set_tpcomb(valor);
                    }
                }
                "nMotor" => {
                    if let Some(valor) = xml.valor() {
                        // J12
                        self.nota.infnfe.det.obj.prod.veicprod.set_nmotor(valor);
                    }
                }
                "CMT" => {
                    if let Some(valor) = xml.valor() {
                        // J13
                        self.nota.infnfe.det.obj.prod.veicprod.set_cmt(valor);
                    }
                }
                "dist" => {
                    if let Some(valor) = xml.valor() {
                        // J14
                        self.nota.infnfe.det.obj.prod.veicprod.set_dist(valor);
                    }
                }
                "anoMod" => {
                    if let Some(valor) = xml.valor() {
                        // J16
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .veicprod
                            .set_anomod(para_int(&valor));
                    }
                }
                "anoFab" => {
                    if let Some(valor) = xml.valor() {
                        // J17
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .veicprod
                            .set_anofab(para_int(&valor));
                    }
                }
                "tpPint" => {
                    if let Some(valor) = xml.valor() {
                        // J18
                        self.nota.infnfe.det.obj.prod.veicprod.set_tppint(valor);
                    }
                }
                "tpVeic" => {
                    if let Some(valor) = xml.valor() {
                        // J19
                        self.nota.infnfe.det.obj.prod.veicprod.set_tpveic(valor);
                    }
                }
                "espVeic" => {
                    if let Some(valor) = xml.valor() {
                        // J20
                        self.nota.infnfe.det.obj.prod.veicprod.set_espveic(valor);
                    }
                }
                "VIN" => {
                    if let Some(valor) = xml.valor() {
                        // J21
                        self.nota.infnfe.det.obj.prod.veicprod.set_vin(valor);
                    }
                }
                "condVeic" => {
                    if let Some(valor) = xml.valor() {
                        // J22
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .veicprod
                            .set_condveic(str_to_cond_veic(&valor));
                    }
                }
                "cMod" => {
                    if let Some(valor) = xml.valor() {
                        // J23
                        self.nota.infnfe.det.obj.prod.veicprod.set_cmod(valor);
                    }
                }
                "cCorDENATRAN" => {
                    if let Some(valor) = xml.valor() {
                        // J24
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .veicprod
                            .set_ccordenatran(valor);
                    }
                }
                "lota" => {
                    if let Some(valor) = xml.valor() {
                        // J25
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .veicprod
                            .set_lota(para_int(&valor));
                    }
                }
                "tpRest" => {
                    if let Some(valor) = xml.valor() {
                        // J26
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .veicprod
                            .set_tprest(str_to_tp_rest(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_med(&mut self, xml: &mut XmlLeitor) {
        // med - K01
        while !xml.terminou("med") {
            match xml.nome() {
                "cProdANVISA" => {
                    if let Some(valor) = xml.valor() {
                        // K01a
                        self.nota.infnfe.det.obj.prod.med.set_cprodanvisa(valor);
                    }
                }
                "xMotivoIsencao" => {
                    if let Some(valor) = xml.valor() {
                        // K01b
                        self.nota.infnfe.det.obj.prod.med.set_xmotivoisencao(valor);
                    }
                }
                "vPMC" => {
                    if let Some(valor) = xml.valor() {
                        // K06
                        self.nota.infnfe.det.obj.prod.med.set_vpmc(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_arma(&mut self, xml: &mut XmlLeitor) {
        // arma - L01
        while !xml.terminou("arma") {
            match xml.nome() {
                "tpArma" => {
                    if let Some(valor) = xml.valor() {
                        // L02
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .arma
                            .obj
                            .set_tparma(str_to_tp_arma(&valor));
                    }
                }
                "nSerie" => {
                    if let Some(valor) = xml.valor() {
                        // L03
                        self.nota.infnfe.det.obj.prod.arma.obj.set_nserie(valor);
                    }
                }
                "nCano" => {
                    if let Some(valor) = xml.valor() {
                        // L04
                        self.nota.infnfe.det.obj.prod.arma.obj.set_ncano(valor);
                    }
                }
                "descr" => {
                    if let Some(valor) = xml.valor() {
                        // L05
                        self.nota.infnfe.det.obj.prod.arma.obj.set_descr(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
        self.nota.infnfe.det.obj.prod.arma.add();
    }

    fn ler_comb(&mut self, xml: &mut XmlLeitor) {
        // comb - LA01
        while !xml.terminou("comb") {
            match xml.nome() {
                "cProdANP" => {
                    if let Some(valor) = xml.valor() {
                        // LA02
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .comb
                            .set_cprodanp(para_int(&valor));
                    }
                }
                "descANP" => {
                    if let Some(valor) = xml.valor() {
                        // LA03
                        self.nota.infnfe.det.obj.prod.comb.set_descanp(valor);
                    }
                }
                "pGLP" => {
                    if let Some(valor) = xml.valor() {
                        // LA03a
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .comb
                            .set_pglp(para_f64(&valor));
                    }
                }
                "pGNn" => {
                    if let Some(valor) = xml.valor() {
                        // LA03b
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .comb
                            .set_pgnn(para_f64(&valor));
                    }
                }
                "pGNi" => {
                    if let Some(valor) = xml.valor() {
                        // LA03c
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .comb
                            .set_pgni(para_f64(&valor));
                    }
                }
                "vPart" => {
                    if let Some(valor) = xml.valor() {
                        // LA03d
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .comb
                            .set_vpart(para_f64(&valor));
                    }
                }
                "CODIF" => {
                    if let Some(valor) = xml.valor() {
                        // LA04
                        self.nota.infnfe.det.obj.prod.comb.set_codif(valor);
                    }
                }
                "qTemp" => {
                    if let Some(valor) = xml.valor() {
                        // LA05
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .comb
                            .set_qtemp(para_f64(&valor));
                    }
                }
                "UFCons" => {
                    if let Some(valor) = xml.valor() {
                        // LA06
                        self.nota.infnfe.det.obj.prod.comb.set_ufcons(valor);
                    }
                }
                // Grupo Informações da CIDE
                "CIDE" => {
                    // LA06
                    self.ler_comb_cide(xml);
                }
                // Grupo Informações do grupo de encerrante
                "encerrante" => {
                    // LA11
                    self.ler_comb_encerrante(xml);
                }
                "pBio" => {
                    if let Some(valor) = xml.valor() {
                        // LA17
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .comb
                            .set_pbio(para_f64(&valor));
                    }
                }
                "origComb" => {
                    // LA18
                    self.ler_comb_orig_comb(xml);
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_comb_orig_comb(&mut self, xml: &mut XmlLeitor) {
        let origens = &mut self.nota.infnfe.det.obj.prod.comb.origcomb;
        origens.obj.clear();
        while xml.proximo_inicio() {
            match xml.nome() {
                "indImport" => {
                    origens
                        .obj
                        .set_indimport(str_to_ind_import(&xml.ler_texto()));
                }
                "cUFOrig" => {
                    origens.obj.set_cuforig(para_int(&xml.ler_texto()));
                }
                "pOrig" => {
                    origens.obj.set_porig(para_f64(&xml.ler_texto()));
                }
                _ => {
                    xml.pular();
                }
            }
        }
        origens.add();
    }

    fn ler_comb_cide(&mut self, xml: &mut XmlLeitor) {
        // CIDE - LA07
        while !xml.terminou("CIDE") {
            match xml.nome() {
                "qBCProd" => {
                    if let Some(valor) = xml.valor() {
                        // LA08
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .comb
                            .cide
                            .set_qbcprod(para_f64(&valor));
                    }
                }
                "vAliqProd" => {
                    if let Some(valor) = xml.valor() {
                        // LA09
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .comb
                            .cide
                            .set_valiqprod(para_f64(&valor));
                    }
                }
                "vCIDE" => {
                    if let Some(valor) = xml.valor() {
                        // LA10
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .comb
                            .cide
                            .set_vcide(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_comb_encerrante(&mut self, xml: &mut XmlLeitor) {
        // encerrante - LA11
        while !xml.terminou("encerrante") {
            match xml.nome() {
                "nBico" => {
                    if let Some(valor) = xml.valor() {
                        // LA12
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .comb
                            .encerrante
                            .set_nbico(para_int(&valor));
                    }
                }
                "nBomba" => {
                    if let Some(valor) = xml.valor() {
                        // LA13
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .comb
                            .encerrante
                            .set_nbomba(para_int(&valor));
                    }
                }
                "nTanque" => {
                    if let Some(valor) = xml.valor() {
                        // LA14
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .comb
                            .encerrante
                            .set_ntanque(para_int(&valor));
                    }
                }
                "vEncIni" => {
                    if let Some(valor) = xml.valor() {
                        // LA15
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .comb
                            .encerrante
                            .set_vencini(para_f64(&valor));
                    }
                }
                "vEncFin" => {
                    if let Some(valor) = xml.valor() {
                        // LA16
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .prod
                            .comb
                            .encerrante
                            .set_vencfin(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_imposto(&mut self, xml: &mut XmlLeitor) {
        // imposto - M01
        while !xml.terminou("imposto") {
            match xml.nome() {
                "vTotTrib" => {
                    if let Some(valor) = xml.valor() {
                        // M02
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .set_vtottrib(para_f64(&valor));
                    }
                }
                // Grupo N01. ICMS Normal e ST
                "ICMS" => {
                    // N01
                    self.ler_icms(xml);
                }
                // Grupo NA. ICMS para a UF de destino
                "ICMSUFDest" => {
                    // NA01
                    self.ler_icms_uf_dest(xml);
                }
                // Grupo O. Imposto sobre Produtos Industrializados
                "IPI" => {
                    // O01
                    self.ler_ipi(xml);
                }
                // Grupo P. Imposto de Importação
                "II" => {
                    // P01
                    self.ler_ii(xml);
                }
                // Grupo Q. PIS
                "PIS" => {
                    // Q01
                    self.ler_pis(xml);
                }
                // Grupo R. PIS ST
                "PISST" => {
                    // R01
                    self.ler_pisst(xml);
                }
                // Grupo S. COFINS
                "COFINS" => {
                    // S01
                    self.ler_cofins(xml);
                }
                // Grupo T. COFINS ST
                "COFINSST" => {
                    // T01
                    self.ler_cofinsst(xml);
                }
                // Grupo U. ISSQN
                "ISSQN" => {
                    // U01
                    self.ler_issqn(xml);
                }
                // Grupo UB. IBS, CBS e Imposto Seletivo
                "IS" => {
                    // UB01
                    ler_is(xml, &mut self.nota.infnfe.det.obj.imposto.is);
                }
                "IBSCBS" => {
                    // UB12
                    ler_ibscbs(xml, &mut self.nota.infnfe.det.obj.imposto.ibscbs);
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_icms(&mut self, xml: &mut XmlLeitor) {
        let mut valor;
        // ICMS - N01
        // tudo que está dentro de ICMS está aqui
        let mut part = false;
        let mut st = false;
        while !xml.terminou("ICMS") {
            match xml.nome() {
                // verifica se é Grupo de Partilha do ICMS
                "ICMSPart" => {
                    part = true;
                }
                // verifica se é Grupo de Repasse de ICMS ST
                "ICMSST" => {
                    st = true;
                }
                "orig" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_orig(str_to_orig(&valor));
                    }
                }
                "CST" => {
                    valor = xml.ler_texto();
                    // se for partilha do icms
                    if part {
                        valor.insert_str(0, "Part");
                        part = false;
                    }
                    // se for ICMS ST
                    if st {
                        if valor == "41" {
                            valor = "ST41".to_string();
                        } else if valor == "60" {
                            valor = "ST60".to_string();
                        }
                        // desativando ICMS ST
                        st = false;
                    }
                    if !valor.is_empty() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_cst(str_to_cst_icms(&valor));
                    }
                }
                "CSOSN" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_csosn(str_to_csosn_icms(&valor));
                    }
                }
                "modBC" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_modbc(str_to_mod_bc(&valor));
                    }
                }
                "vBC" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vbc(para_f64(&valor));
                    }
                }
                "pICMS" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_picms(para_f64(&valor));
                    }
                }
                "vICMS" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vicms(para_f64(&valor));
                    }
                }
                "pFCP" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_pfcp(para_f64(&valor));
                    }
                }
                "vFCP" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vfcp(para_f64(&valor));
                    }
                }
                "vBCFCP" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vbcfcp(para_f64(&valor));
                    }
                }
                "modBCST" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_modbcst(str_to_mod_bc_st(&valor));
                    }
                }
                "pMVAST" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_pmvast(para_f64(&valor));
                    }
                }
                "pRedBCST" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_predbcst(para_f64(&valor));
                    }
                }
                "vBCST" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vbcst(para_f64(&valor));
                    }
                }
                "pICMSST" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_picmsst(para_f64(&valor));
                    }
                }
                "vICMSST" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vicmsst(para_f64(&valor));
                    }
                }
                "vBCFCPST" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vbcfcpst(para_f64(&valor));
                    }
                }
                "pFCPST" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_pfcpst(para_f64(&valor));
                    }
                }
                "vFCPST" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vfcpst(para_f64(&valor));
                    }
                }
                "vICMSDeson" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vicmsdeson(para_f64(&valor));
                    }
                }
                "indDeduzDeson" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_inddeduzdeson(str_to_ind_deduz_deson(&valor));
                    }
                }
                "motDesICMS" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_motdesicms(str_to_mot_des_icms(&valor));
                    }
                }
                "vICMSOp" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vicmsop(para_f64(&valor));
                    }
                }
                "pDif" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_pdif(para_f64(&valor));
                    }
                }
                "vICMSDif" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vicmsdif(para_f64(&valor));
                    }
                }
                "vBCSTRet" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vbcstret(para_f64(&valor));
                    }
                }
                "pST" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_pst(para_f64(&valor));
                    }
                }
                "vICMSSubstituto" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vicmssubstituto(para_f64(&valor));
                    }
                }
                "vICMSSTRet" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vicmsstret(para_f64(&valor));
                    }
                }
                "vBCFCPSTRet" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vbcfcpstret(para_f64(&valor));
                    }
                }
                "pFCPSTRet" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_pfcpstret(para_f64(&valor));
                    }
                }
                "vFCPSTRet" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vfcpstret(para_f64(&valor));
                    }
                }
                "vBCSTDest" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vbcstdest(para_f64(&valor));
                    }
                }
                "vICMSSTDest" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vicmsstdest(para_f64(&valor));
                    }
                }
                "pRedBCEfet" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_predbcefet(para_f64(&valor));
                    }
                }
                "vBCEfet" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vbcefet(para_f64(&valor));
                    }
                }
                "pICMSEfet" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_picmsefet(para_f64(&valor));
                    }
                }
                "vICMSEfet" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vicmsefet(para_f64(&valor));
                    }
                }
                "pBCOp" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_pbcop(para_f64(&valor));
                    }
                }
                "UFST" => {
                    if let Some(valor) = xml.valor() {
                        self.nota.infnfe.det.obj.imposto.icms.set_ufst(valor);
                    }
                }
                "cBenefRBC" => {
                    self.nota
                        .infnfe
                        .det
                        .obj
                        .imposto
                        .icms
                        .set_cbenefrbc(xml.ler_texto());
                }
                "pRedBC" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_predbc(para_f64(&valor));
                    }
                }
                "pCredSN" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_pcredsn(para_f64(&valor));
                    }
                }
                "vCredICMSSN" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vcredicmssn(para_f64(&valor));
                    }
                }
                "vICMSSTDeson" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vicmsstdeson(para_f64(&valor));
                    }
                }
                "motDesICMSST" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_motdesicmsst(str_to_mot_des_icms(&valor));
                    }
                }
                "pFCPDif" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_pfcpdif(para_f64(&valor));
                    }
                }
                "vFCPDif" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vfcpdif(para_f64(&valor));
                    }
                }
                "vFCPEfet" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vfcpefet(para_f64(&valor));
                    }
                }
                "qBCMono" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_qbcmono(para_f64(&valor));
                    }
                }
                "adRemICMS" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_adremicms(para_f64(&valor));
                    }
                }
                "vICMSMono" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vicmsmono(para_f64(&valor));
                    }
                }
                "qBCMonoReten" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_qbcmonoreten(para_f64(&valor));
                    }
                }
                "adRemICMSReten" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_adremicmsreten(para_f64(&valor));
                    }
                }
                "vICMSMonoReten" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vicmsmonoreten(para_f64(&valor));
                    }
                }
                "pRedAdRem" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_predadrem(para_f64(&valor));
                    }
                }
                "vICMSMonoOp" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vicmsmonoop(para_f64(&valor));
                    }
                }
                "vICMSMonoDif" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vicmsmonodif(para_f64(&valor));
                    }
                }
                "qBCMonoRet" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_qbcmonoret(para_f64(&valor));
                    }
                }
                "adRemICMSRet" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_adremicmsret(para_f64(&valor));
                    }
                }
                "vICMSMonoRet" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vicmsmonoret(para_f64(&valor));
                    }
                }
                "motRedAdRem" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_motredadrem(str_to_mot_red_ad_rem(&valor));
                    }
                }
                "vICMSPrevisto" => {
                    if let Some(valor) = xml.valor() {
                        // NB02
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icms
                            .set_vicmsprevisto(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_icms_uf_dest(&mut self, xml: &mut XmlLeitor) {
        // ICMSUFDest - NA01
        while !xml.terminou("ICMSUFDest") {
            match xml.nome() {
                "vBCUFDest" => {
                    if let Some(valor) = xml.valor() {
                        // NA03
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icmsufdest
                            .set_vbcufdest(para_f64(&valor));
                    }
                }
                "vBCFCPUFDest" => {
                    if let Some(valor) = xml.valor() {
                        // NA04
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icmsufdest
                            .set_vbcfcpufdest(para_f64(&valor));
                    }
                }
                "pFCPUFDest" => {
                    if let Some(valor) = xml.valor() {
                        // NA05
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icmsufdest
                            .set_pfcpufdest(para_f64(&valor));
                    }
                }
                "pICMSUFDest" => {
                    if let Some(valor) = xml.valor() {
                        // NA07
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icmsufdest
                            .set_picmsufdest(para_f64(&valor));
                    }
                }
                "pICMSInter" => {
                    if let Some(valor) = xml.valor() {
                        // NA09
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icmsufdest
                            .set_picmsinter(para_f64(&valor));
                    }
                }
                "pICMSInterPart" => {
                    if let Some(valor) = xml.valor() {
                        // NA11
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icmsufdest
                            .set_picmsinterpart(para_f64(&valor));
                    }
                }
                "vFCPUFDest" => {
                    if let Some(valor) = xml.valor() {
                        // NA13
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icmsufdest
                            .set_vfcpufdest(para_f64(&valor));
                    }
                }
                "vICMSUFDest" => {
                    if let Some(valor) = xml.valor() {
                        // NA15
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icmsufdest
                            .set_vicmsufdest(para_f64(&valor));
                    }
                }
                "vICMSUFRemet" => {
                    if let Some(valor) = xml.valor() {
                        // NA17
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .icmsufdest
                            .set_vicmsufremet(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_ipi(&mut self, xml: &mut XmlLeitor) {
        // O01 - IPI
        while !xml.terminou("IPI") {
            match xml.nome() {
                "CNPJProd" => {
                    if let Some(valor) = xml.valor() {
                        // O03
                        self.nota.infnfe.det.obj.imposto.ipi.set_cnpjprod(valor);
                    }
                }
                "cSelo" => {
                    if let Some(valor) = xml.valor() {
                        // O04
                        self.nota.infnfe.det.obj.imposto.ipi.set_cselo(valor);
                    }
                }
                "qSelo" => {
                    if let Some(valor) = xml.valor() {
                        // O05
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .ipi
                            .set_qselo(para_int(&valor));
                    }
                }
                "cEnq" => {
                    if let Some(valor) = xml.valor() {
                        // O06
                        self.nota.infnfe.det.obj.imposto.ipi.set_cenq(valor);
                    }
                }
                // O07 - IPITrib / O08 - IPINT
                "CST" => {
                    if let Some(valor) = xml.valor() {
                        // O09
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .ipi
                            .set_cst(str_to_cst_ipi(&valor));
                    }
                }
                "vBC" => {
                    if let Some(valor) = xml.valor() {
                        // O10
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .ipi
                            .set_vbc(para_f64(&valor));
                    }
                }
                "pIPI" => {
                    if let Some(valor) = xml.valor() {
                        // O13
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .ipi
                            .set_pipi(para_f64(&valor));
                    }
                }
                "qUnid" => {
                    if let Some(valor) = xml.valor() {
                        // O11
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .ipi
                            .set_qunid(para_f64(&valor));
                    }
                }
                "vUnid" => {
                    if let Some(valor) = xml.valor() {
                        // O12
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .ipi
                            .set_vunid(para_f64(&valor));
                    }
                }
                "vIPI" => {
                    if let Some(valor) = xml.valor() {
                        // O14
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .ipi
                            .set_vipi(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_ii(&mut self, xml: &mut XmlLeitor) {
        // P01 - II
        while !xml.terminou("II") {
            match xml.nome() {
                "vBC" => {
                    if let Some(valor) = xml.valor() {
                        // P02
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .ii
                            .set_vbc(para_f64(&valor));
                    }
                }
                "vDespAdu" => {
                    if let Some(valor) = xml.valor() {
                        // P03
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .ii
                            .set_vdespadu(para_f64(&valor));
                    }
                }
                "vII" => {
                    if let Some(valor) = xml.valor() {
                        // P04
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .ii
                            .set_vii(para_f64(&valor));
                    }
                }
                "vIOF" => {
                    if let Some(valor) = xml.valor() {
                        // P05
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .ii
                            .set_viof(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_pis(&mut self, xml: &mut XmlLeitor) {
        // Q01 - PIS / Q02 - PISAliq / Q03 - PISQtde / Q04 - PISNT / Q05 - PISOutr
        while !xml.terminou("PIS") {
            match xml.nome() {
                "CST" => {
                    if let Some(valor) = xml.valor() {
                        // Q06
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .pis
                            .set_cst(str_to_cst_pis(&valor));
                    }
                }
                "vBC" => {
                    if let Some(valor) = xml.valor() {
                        // Q07
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .pis
                            .set_vbc(para_f64(&valor));
                    }
                }
                "pPIS" => {
                    if let Some(valor) = xml.valor() {
                        // Q08
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .pis
                            .set_ppis(para_f64(&valor));
                    }
                }
                "vPIS" => {
                    if let Some(valor) = xml.valor() {
                        // Q09
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .pis
                            .set_vpis(para_f64(&valor));
                    }
                }
                "qBCProd" => {
                    if let Some(valor) = xml.valor() {
                        // Q10
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .pis
                            .set_qbcprod(para_f64(&valor));
                    }
                }
                "vAliqProd" => {
                    if let Some(valor) = xml.valor() {
                        // Q10
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .pis
                            .set_valiqprod(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_pisst(&mut self, xml: &mut XmlLeitor) {
        // R01 - PISST
        while !xml.terminou("PISST") {
            match xml.nome() {
                "vBC" => {
                    if let Some(valor) = xml.valor() {
                        // R02
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .pisst
                            .set_vbc(para_f64(&valor));
                    }
                }
                "pPIS" => {
                    if let Some(valor) = xml.valor() {
                        // R03
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .pisst
                            .set_ppis(para_f64(&valor));
                    }
                }
                "qBCProd" => {
                    if let Some(valor) = xml.valor() {
                        // R04
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .pisst
                            .set_qbcprod(para_f64(&valor));
                    }
                }
                "vAliqProd" => {
                    if let Some(valor) = xml.valor() {
                        // R05
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .pisst
                            .set_valiqprod(para_f64(&valor));
                    }
                }
                "vPIS" => {
                    if let Some(valor) = xml.valor() {
                        // R06
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .pisst
                            .set_vpis(para_f64(&valor));
                    }
                }
                "indSomaPISST" => {
                    if let Some(valor) = xml.valor() {
                        // R07
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .pisst
                            .set_indsomapisst(str_to_ind_tot(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_cofins(&mut self, xml: &mut XmlLeitor) {
        // S01 - COFINS / S02 - COFINSAliq / S03 - COFINSQtde / S04 - COFINSNT / S05 - COFINSOutr
        while !xml.terminou("COFINS") {
            match xml.nome() {
                "CST" => {
                    if let Some(valor) = xml.valor() {
                        // S06
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .cofins
                            .set_cst(str_to_cst_cofins(&valor));
                    }
                }
                "vBC" => {
                    if let Some(valor) = xml.valor() {
                        // S07
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .cofins
                            .set_vbc(para_f64(&valor));
                    }
                }
                "pCOFINS" => {
                    if let Some(valor) = xml.valor() {
                        // S08
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .cofins
                            .set_pcofins(para_f64(&valor));
                    }
                }
                "vCOFINS" => {
                    if let Some(valor) = xml.valor() {
                        // S11
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .cofins
                            .set_vcofins(para_f64(&valor));
                    }
                }
                "qBCProd" => {
                    if let Some(valor) = xml.valor() {
                        // S09
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .cofins
                            .set_qbcprod(para_f64(&valor));
                    }
                }
                "vAliqProd" => {
                    if let Some(valor) = xml.valor() {
                        // S10
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .cofins
                            .set_valiqprod(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_cofinsst(&mut self, xml: &mut XmlLeitor) {
        // T01 - PISST
        while !xml.terminou("COFINSST") {
            match xml.nome() {
                "vBC" => {
                    if let Some(valor) = xml.valor() {
                        // T02
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .cofinsst
                            .set_vbc(para_f64(&valor));
                    }
                }
                "pCOFINS" => {
                    if let Some(valor) = xml.valor() {
                        // T03
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .cofinsst
                            .set_pcofins(para_f64(&valor));
                    }
                }
                "qBCProd" => {
                    if let Some(valor) = xml.valor() {
                        // T04
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .cofinsst
                            .set_qbcprod(para_f64(&valor));
                    }
                }
                "vAliqProd" => {
                    if let Some(valor) = xml.valor() {
                        // T05
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .cofinsst
                            .set_valiqprod(para_f64(&valor));
                    }
                }
                "vCOFINS" => {
                    if let Some(valor) = xml.valor() {
                        // T06
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .cofinsst
                            .set_vcofins(para_f64(&valor));
                    }
                }
                "indSomaCOFINSST" => {
                    if let Some(valor) = xml.valor() {
                        // T07
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .cofinsst
                            .set_indsomacofinsst(str_to_ind_tot(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_issqn(&mut self, xml: &mut XmlLeitor) {
        // U01 - ISSQN
        while !xml.terminou("ISSQN") {
            match xml.nome() {
                "vBC" => {
                    if let Some(valor) = xml.valor() {
                        // U02
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .issqn
                            .set_vbc(para_f64(&valor));
                    }
                }
                "vAliq" => {
                    if let Some(valor) = xml.valor() {
                        // U03
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .issqn
                            .set_valiq(para_f64(&valor));
                    }
                }
                "vISSQN" => {
                    if let Some(valor) = xml.valor() {
                        // U04
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .issqn
                            .set_vissqn(para_f64(&valor));
                    }
                }
                "cMunFG" => {
                    if let Some(valor) = xml.valor() {
                        // U05
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .issqn
                            .set_cmunfg(para_int(&valor));
                    }
                }
                "cListServ" => {
                    if let Some(valor) = xml.valor() {
                        // U06
                        self.nota.infnfe.det.obj.imposto.issqn.set_clistserv(valor);
                    }
                }
                "vDeducao" => {
                    if let Some(valor) = xml.valor() {
                        // U07
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .issqn
                            .set_vdeducao(para_f64(&valor));
                    }
                }
                "vOutro" => {
                    if let Some(valor) = xml.valor() {
                        // U08
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .issqn
                            .set_voutro(para_f64(&valor));
                    }
                }
                "vDescIncond" => {
                    if let Some(valor) = xml.valor() {
                        // U09
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .issqn
                            .set_vdescincond(para_f64(&valor));
                    }
                }
                "vDescCond" => {
                    if let Some(valor) = xml.valor() {
                        // U10
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .issqn
                            .set_vdesccond(para_f64(&valor));
                    }
                }
                "vISSRet" => {
                    if let Some(valor) = xml.valor() {
                        // U11
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .issqn
                            .set_vissret(para_f64(&valor));
                    }
                }
                "indISS" => {
                    if let Some(valor) = xml.valor() {
                        // U12
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .issqn
                            .set_indiss(str_to_ind_iss(&valor));
                    }
                }
                "cServico" => {
                    if let Some(valor) = xml.valor() {
                        // U13
                        self.nota.infnfe.det.obj.imposto.issqn.set_cservico(valor);
                    }
                }
                "cMun" => {
                    if let Some(valor) = xml.valor() {
                        // U14
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .issqn
                            .set_cmun(para_int(&valor));
                    }
                }
                "cPais" => {
                    if let Some(valor) = xml.valor() {
                        // U15
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .issqn
                            .set_cpais(para_int(&valor));
                    }
                }
                "nProcesso" => {
                    if let Some(valor) = xml.valor() {
                        // U16
                        self.nota.infnfe.det.obj.imposto.issqn.set_nprocesso(valor);
                    }
                }
                "indIncentivo" => {
                    if let Some(valor) = xml.valor() {
                        // U17
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .imposto
                            .issqn
                            .set_indincentivo(str_to_ind_incentivo(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_imposto_devol(&mut self, xml: &mut XmlLeitor) {
        // UA01 - impostoDevol
        while !xml.terminou("impostoDevol") {
            match xml.nome() {
                "pDevol" => {
                    if let Some(valor) = xml.valor() {
                        // UA02
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .impostodevol
                            .set_pdevol(para_f64(&valor));
                    }
                }
                "vIPIDevol" => {
                    if let Some(valor) = xml.valor() {
                        // UA04
                        self.nota
                            .infnfe
                            .det
                            .obj
                            .impostodevol
                            .set_vipidevol(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_obs_item(&mut self, xml: &mut XmlLeitor) {
        let mut valor;
        // Grupo VA. Observações de uso livre (para o item da NF-e)
        while !xml.terminou("obsItem") {
            match xml.nome() {
                // VA02 - obsCont
                "obsCont" => {
                    while !xml.terminou("obsCont") {
                        if xml.tem_atributo("xCampo") {
                            // VA03 - atributo do grupo
                            self.nota
                                .infnfe
                                .det
                                .obj
                                .obsitem
                                .obscont
                                .set_xcampo(xml.atributo("xCampo"));
                        }
                        if xml.nome() == "xTexto" {
                            // VA04
                            valor = xml.ler_texto();
                            if !valor.is_empty() {
                                self.nota.infnfe.det.obj.obsitem.obscont.set_xtexto(valor);
                            }
                        }
                        xml.avancar();
                    }
                }
                // VA05 - obsFisco
                "obsFisco" => {
                    while !xml.terminou("obsFisco") {
                        if xml.tem_atributo("xCampo") {
                            // VA06 - atributo do grupo
                            self.nota
                                .infnfe
                                .det
                                .obj
                                .obsitem
                                .obsfisco
                                .set_xcampo(xml.atributo("xCampo"));
                        }
                        if xml.nome() == "xTexto" {
                            // VA07
                            valor = xml.ler_texto();
                            if !valor.is_empty() {
                                self.nota.infnfe.det.obj.obsitem.obsfisco.set_xtexto(valor);
                            }
                        }
                        xml.avancar();
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_total(&mut self, xml: &mut XmlLeitor) {
        // W01 - total
        while !xml.terminou("total") {
            match xml.nome() {
                "vProdLiqTot" => {
                    if let Some(valor) = xml.valor() {
                        // W01a
                        self.nota.infnfe.total.set_vprodliqtot(para_f64(&valor));
                    }
                }
                "ICMSTot" => {
                    // W02
                    self.ler_icms_tot(xml);
                }
                "ISSQNtot" => {
                    // W17
                    self.ler_issq_ntot(xml);
                }
                "retTrib" => {
                    // W23
                    self.ler_ret_trib(xml);
                }
                "ISTot" => {
                    // W31
                    ler_is_tot(xml, &mut self.nota.infnfe.total.istot);
                }
                "IBSCBSTot" => {
                    // W34
                    ler_ibscbs_tot(xml, &mut self.nota.infnfe.total.ibscbstot);
                }
                "vNFTot" => {
                    // W60
                    self.nota
                        .infnfe
                        .total
                        .set_vnftot(para_f64(&xml.ler_texto()));
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_icms_tot(&mut self, xml: &mut XmlLeitor) {
        // W02 - ICMSTot
        while !xml.terminou("ICMSTot") {
            match xml.nome() {
                "vBC" => {
                    if let Some(valor) = xml.valor() {
                        // W03
                        self.nota.infnfe.total.icmstot.set_vbc(para_f64(&valor));
                    }
                }
                "vICMS" => {
                    if let Some(valor) = xml.valor() {
                        // W04
                        self.nota.infnfe.total.icmstot.set_vicms(para_f64(&valor));
                    }
                }
                "vICMSDeson" => {
                    if let Some(valor) = xml.valor() {
                        // W04a
                        self.nota
                            .infnfe
                            .total
                            .icmstot
                            .set_vicmsdeson(para_f64(&valor));
                    }
                }
                "vFCPUFDest" => {
                    if let Some(valor) = xml.valor() {
                        // W04c
                        self.nota
                            .infnfe
                            .total
                            .icmstot
                            .set_vfcpufdest(para_f64(&valor));
                    }
                }
                "vICMSUFDest" => {
                    if let Some(valor) = xml.valor() {
                        // W04e
                        self.nota
                            .infnfe
                            .total
                            .icmstot
                            .set_vicmsufdest(para_f64(&valor));
                    }
                }
                "vICMSUFRemet" => {
                    if let Some(valor) = xml.valor() {
                        // W04g
                        self.nota
                            .infnfe
                            .total
                            .icmstot
                            .set_vicmsufremet(para_f64(&valor));
                    }
                }
                "vFCP" => {
                    if let Some(valor) = xml.valor() {
                        // W04h
                        self.nota.infnfe.total.icmstot.set_vfcp(para_f64(&valor));
                    }
                }
                "vBCST" => {
                    if let Some(valor) = xml.valor() {
                        // W05
                        self.nota.infnfe.total.icmstot.set_vbcst(para_f64(&valor));
                    }
                }
                "vST" => {
                    if let Some(valor) = xml.valor() {
                        // W06
                        self.nota.infnfe.total.icmstot.set_vst(para_f64(&valor));
                    }
                }
                "vFCPST" => {
                    if let Some(valor) = xml.valor() {
                        // W06a
                        self.nota.infnfe.total.icmstot.set_vfcpst(para_f64(&valor));
                    }
                }
                "vFCPSTRet" => {
                    if let Some(valor) = xml.valor() {
                        // W06b
                        self.nota
                            .infnfe
                            .total
                            .icmstot
                            .set_vfcpstret(para_f64(&valor));
                    }
                }
                "vProd" => {
                    if let Some(valor) = xml.valor() {
                        // W07
                        self.nota.infnfe.total.icmstot.set_vprod(para_f64(&valor));
                    }
                }
                "vFrete" => {
                    if let Some(valor) = xml.valor() {
                        // W08
                        self.nota.infnfe.total.icmstot.set_vfrete(para_f64(&valor));
                    }
                }
                "vSeg" => {
                    if let Some(valor) = xml.valor() {
                        // W09
                        self.nota.infnfe.total.icmstot.set_vseg(para_f64(&valor));
                    }
                }
                "vDesc" => {
                    if let Some(valor) = xml.valor() {
                        // W010
                        self.nota.infnfe.total.icmstot.set_vdesc(para_f64(&valor));
                    }
                }
                "vII" => {
                    if let Some(valor) = xml.valor() {
                        // W11
                        self.nota.infnfe.total.icmstot.set_vii(para_f64(&valor));
                    }
                }
                "vIPI" => {
                    if let Some(valor) = xml.valor() {
                        // W12
                        self.nota.infnfe.total.icmstot.set_vipi(para_f64(&valor));
                    }
                }
                "vIPIDevol" => {
                    if let Some(valor) = xml.valor() {
                        // W12a
                        self.nota
                            .infnfe
                            .total
                            .icmstot
                            .set_vipidevol(para_f64(&valor));
                    }
                }
                "vPIS" => {
                    if let Some(valor) = xml.valor() {
                        // W13
                        self.nota.infnfe.total.icmstot.set_vpis(para_f64(&valor));
                    }
                }
                "vCOFINS" => {
                    if let Some(valor) = xml.valor() {
                        // W14
                        self.nota.infnfe.total.icmstot.set_vcofins(para_f64(&valor));
                    }
                }
                "vOutro" => {
                    if let Some(valor) = xml.valor() {
                        // W15
                        self.nota.infnfe.total.icmstot.set_voutro(para_f64(&valor));
                    }
                }
                "vNF" => {
                    if let Some(valor) = xml.valor() {
                        // W16
                        self.nota.infnfe.total.icmstot.set_vnf(para_f64(&valor));
                    }
                }
                "vTotTrib" => {
                    if let Some(valor) = xml.valor() {
                        // W16a
                        self.nota
                            .infnfe
                            .total
                            .icmstot
                            .set_vtottrib(para_f64(&valor));
                    }
                }
                "qBCMono" => {
                    if let Some(valor) = xml.valor() {
                        self.nota.infnfe.total.icmstot.set_qbcmono(para_f64(&valor));
                    }
                }
                "vICMSMono" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .total
                            .icmstot
                            .set_vicmsmono(para_f64(&valor));
                    }
                }
                "qBCMonoReten" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .total
                            .icmstot
                            .set_qbcmonoreten(para_f64(&valor));
                    }
                }
                "vICMSMonoReten" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .total
                            .icmstot
                            .set_vicmsmonoreten(para_f64(&valor));
                    }
                }
                "qBCMonoRet" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .total
                            .icmstot
                            .set_qbcmonoret(para_f64(&valor));
                    }
                }
                "vICMSMonoRet" => {
                    if let Some(valor) = xml.valor() {
                        self.nota
                            .infnfe
                            .total
                            .icmstot
                            .set_vicmsmonoret(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_issq_ntot(&mut self, xml: &mut XmlLeitor) {
        // W17 - ISSQNtot
        while !xml.terminou("ISSQNtot") {
            match xml.nome() {
                "vServ" => {
                    if let Some(valor) = xml.valor() {
                        // W18
                        self.nota.infnfe.total.issqntot.set_vserv(para_f64(&valor));
                    }
                }
                "vBC" => {
                    if let Some(valor) = xml.valor() {
                        // W19
                        self.nota.infnfe.total.issqntot.set_vbc(para_f64(&valor));
                    }
                }
                "vISS" => {
                    if let Some(valor) = xml.valor() {
                        // W20
                        self.nota.infnfe.total.issqntot.set_viss(para_f64(&valor));
                    }
                }
                "vPIS" => {
                    if let Some(valor) = xml.valor() {
                        // W21
                        self.nota.infnfe.total.issqntot.set_vpis(para_f64(&valor));
                    }
                }
                "vCOFINS" => {
                    if let Some(valor) = xml.valor() {
                        // 22
                        self.nota
                            .infnfe
                            .total
                            .issqntot
                            .set_vcofins(para_f64(&valor));
                    }
                }
                "dCompet" => {
                    if let Some(valor) = xml.valor() {
                        // W22a
                        self.nota
                            .infnfe
                            .total
                            .issqntot
                            .set_dcompet(ler_data(&valor));
                    }
                }
                "vDeducao" => {
                    if let Some(valor) = xml.valor() {
                        // W22b
                        self.nota
                            .infnfe
                            .total
                            .issqntot
                            .set_vdeducao(para_f64(&valor));
                    }
                }
                "vOutro" => {
                    if let Some(valor) = xml.valor() {
                        // W22c
                        self.nota.infnfe.total.issqntot.set_voutro(para_f64(&valor));
                    }
                }
                "vDescIncond" => {
                    if let Some(valor) = xml.valor() {
                        // W22d
                        self.nota
                            .infnfe
                            .total
                            .issqntot
                            .set_vdescincond(para_f64(&valor));
                    }
                }
                "vDescCond" => {
                    if let Some(valor) = xml.valor() {
                        // W22e
                        self.nota
                            .infnfe
                            .total
                            .issqntot
                            .set_vdesccond(para_f64(&valor));
                    }
                }
                "vISSRet" => {
                    if let Some(valor) = xml.valor() {
                        // W22f
                        self.nota
                            .infnfe
                            .total
                            .issqntot
                            .set_vissret(para_f64(&valor));
                    }
                }
                "cRegTrib" => {
                    if let Some(valor) = xml.valor() {
                        // W22g
                        self.nota
                            .infnfe
                            .total
                            .issqntot
                            .set_cregtrib(str_to_c_reg_trib(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_ret_trib(&mut self, xml: &mut XmlLeitor) {
        // W23 - retTrib
        while !xml.terminou("retTrib") {
            match xml.nome() {
                "vRetPIS" => {
                    if let Some(valor) = xml.valor() {
                        // W24
                        self.nota.infnfe.total.rettrib.set_vretpis(para_f64(&valor));
                    }
                }
                "vRetCOFINS" => {
                    if let Some(valor) = xml.valor() {
                        // W25
                        self.nota
                            .infnfe
                            .total
                            .rettrib
                            .set_vretcofins(para_f64(&valor));
                    }
                }
                "vRetCSLL" => {
                    if let Some(valor) = xml.valor() {
                        // W26
                        self.nota
                            .infnfe
                            .total
                            .rettrib
                            .set_vretcsll(para_f64(&valor));
                    }
                }
                "vBCIRRF" => {
                    if let Some(valor) = xml.valor() {
                        // W27
                        self.nota.infnfe.total.rettrib.set_vbcirrf(para_f64(&valor));
                    }
                }
                "vIRRF" => {
                    if let Some(valor) = xml.valor() {
                        // W28
                        self.nota.infnfe.total.rettrib.set_virrf(para_f64(&valor));
                    }
                }
                "vBCRetPrev" => {
                    if let Some(valor) = xml.valor() {
                        // W29
                        self.nota
                            .infnfe
                            .total
                            .rettrib
                            .set_vbcretprev(para_f64(&valor));
                    }
                }
                "vRetPrev" => {
                    if let Some(valor) = xml.valor() {
                        // W30
                        self.nota
                            .infnfe
                            .total
                            .rettrib
                            .set_vretprev(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_transp(&mut self, xml: &mut XmlLeitor) {
        // X01 - transp
        while !xml.terminou("transp") {
            match xml.nome() {
                "modFrete" => {
                    if let Some(valor) = xml.valor() {
                        // X02
                        self.nota
                            .infnfe
                            .transp
                            .set_modfrete(str_to_mod_frete(&valor));
                    }
                }
                // Grupo Transportador
                "transporta" => {
                    // X03
                    self.ler_transp_transporta(xml);
                }
                // Grupo Retenção ICMS transporte
                "retTransp" => {
                    // X11
                    self.ler_transp_ret_transp(xml);
                }
                // Grupo Veículo Transporte
                "veicTransp" => {
                    // X18
                    self.ler_transp_veic_transp(xml);
                }
                // Grupo Reboque
                "reboque" => {
                    // X22
                    self.ler_transp_reboque(xml);
                }
                "vagao" => {
                    if let Some(valor) = xml.valor() {
                        // X25a
                        self.nota.infnfe.transp.set_vagao(valor);
                    }
                }
                "balsa" => {
                    if let Some(valor) = xml.valor() {
                        // X25b
                        self.nota.infnfe.transp.set_balsa(valor);
                    }
                }
                // Grupo Volumes
                "vol" => {
                    // X26
                    self.ler_transp_vol(xml);
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_transp_transporta(&mut self, xml: &mut XmlLeitor) {
        // X03 - transporta
        while !xml.terminou("transporta") {
            match xml.nome() {
                "CNPJ" => {
                    if let Some(valor) = xml.valor() {
                        // X04
                        self.nota.infnfe.transp.transporta.set_cnpj(valor);
                    }
                }
                "CPF" => {
                    if let Some(valor) = xml.valor() {
                        // X05
                        self.nota.infnfe.transp.transporta.set_cpf(valor);
                    }
                }
                "xNome" => {
                    if let Some(valor) = xml.valor() {
                        // X06
                        self.nota.infnfe.transp.transporta.set_xnome(valor);
                    }
                }
                "IE" => {
                    if let Some(valor) = xml.valor() {
                        // X07
                        self.nota.infnfe.transp.transporta.set_ie(valor);
                    }
                }
                "xEnder" => {
                    if let Some(valor) = xml.valor() {
                        // X08
                        self.nota.infnfe.transp.transporta.set_xender(valor);
                    }
                }
                "xMun" => {
                    if let Some(valor) = xml.valor() {
                        // X09
                        self.nota.infnfe.transp.transporta.set_xmun(valor);
                    }
                }
                "UF" => {
                    if let Some(valor) = xml.valor() {
                        // X10
                        self.nota.infnfe.transp.transporta.set_uf(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_transp_ret_transp(&mut self, xml: &mut XmlLeitor) {
        // X11 - retTransp
        while !xml.terminou("retTransp") {
            match xml.nome() {
                "vServ" => {
                    if let Some(valor) = xml.valor() {
                        // X12
                        self.nota
                            .infnfe
                            .transp
                            .rettransp
                            .set_vserv(para_f64(&valor));
                    }
                }
                "vBCRet" => {
                    if let Some(valor) = xml.valor() {
                        // X13
                        self.nota
                            .infnfe
                            .transp
                            .rettransp
                            .set_vbcret(para_f64(&valor));
                    }
                }
                "pICMSRet" => {
                    if let Some(valor) = xml.valor() {
                        // X14
                        self.nota
                            .infnfe
                            .transp
                            .rettransp
                            .set_picmsret(para_f64(&valor));
                    }
                }
                "vICMSRet" => {
                    if let Some(valor) = xml.valor() {
                        // X15
                        self.nota
                            .infnfe
                            .transp
                            .rettransp
                            .set_vicmsret(para_f64(&valor));
                    }
                }
                "CFOP" => {
                    if let Some(valor) = xml.valor() {
                        // X16
                        self.nota.infnfe.transp.rettransp.set_cfop(valor);
                    }
                }
                "cMunFG" => {
                    if let Some(valor) = xml.valor() {
                        // X17
                        self.nota
                            .infnfe
                            .transp
                            .rettransp
                            .set_cmunfg(para_int(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_transp_veic_transp(&mut self, xml: &mut XmlLeitor) {
        // X18 - veicTransp
        while !xml.terminou("veicTransp") {
            match xml.nome() {
                "placa" => {
                    if let Some(valor) = xml.valor() {
                        // X19
                        self.nota.infnfe.transp.veictransp.set_placa(valor);
                    }
                }
                "UF" => {
                    if let Some(valor) = xml.valor() {
                        // X20
                        self.nota.infnfe.transp.veictransp.set_uf(valor);
                    }
                }
                "RNTC" => {
                    if let Some(valor) = xml.valor() {
                        // X21
                        self.nota.infnfe.transp.veictransp.set_rntc(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_transp_reboque(&mut self, xml: &mut XmlLeitor) {
        // X22 - reboque
        while !xml.terminou("reboque") {
            match xml.nome() {
                "placa" => {
                    if let Some(valor) = xml.valor() {
                        // X23
                        self.nota.infnfe.transp.reboque.obj.set_placa(valor);
                    }
                }
                "UF" => {
                    if let Some(valor) = xml.valor() {
                        // X24
                        self.nota.infnfe.transp.reboque.obj.set_uf(valor);
                    }
                }
                "RNTC" => {
                    if let Some(valor) = xml.valor() {
                        // X25
                        self.nota.infnfe.transp.reboque.obj.set_rntc(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
        self.nota.infnfe.transp.reboque.add();
    }

    fn ler_transp_vol(&mut self, xml: &mut XmlLeitor) {
        // X26 - vol
        while !xml.terminou("vol") {
            match xml.nome() {
                "qVol" => {
                    if let Some(valor) = xml.valor() {
                        // X27
                        self.nota.infnfe.transp.vol.obj.set_qvol(para_f64(&valor));
                    }
                }
                "esp" => {
                    if let Some(valor) = xml.valor() {
                        // X28
                        self.nota.infnfe.transp.vol.obj.set_esp(valor);
                    }
                }
                "marca" => {
                    if let Some(valor) = xml.valor() {
                        // X29
                        self.nota.infnfe.transp.vol.obj.set_marca(valor);
                    }
                }
                "nVol" => {
                    if let Some(valor) = xml.valor() {
                        // X30
                        self.nota.infnfe.transp.vol.obj.set_nvol(valor);
                    }
                }
                "pesoL" => {
                    if let Some(valor) = xml.valor() {
                        // X31
                        self.nota.infnfe.transp.vol.obj.set_pesol(para_f64(&valor));
                    }
                }
                "pesoB" => {
                    if let Some(valor) = xml.valor() {
                        // X32
                        self.nota.infnfe.transp.vol.obj.set_pesob(para_f64(&valor));
                    }
                }
                // Grupo Lacres
                "lacres" => {
                    // X33
                    self.ler_transp_vol_lacres(xml);
                }
                _ => {}
            }
            xml.avancar();
        }
        self.nota.infnfe.transp.vol.add();
    }

    fn ler_transp_vol_lacres(&mut self, xml: &mut XmlLeitor) {
        let mut valor;
        // X33 - lacres
        while !xml.terminou("lacres") {
            if xml.nome() == "nLacre" {
                // X34
                valor = xml.ler_texto();
                if !valor.is_empty() {
                    self.nota.infnfe.transp.vol.obj.lacres.obj.set_nlacre(valor);
                }
            }
            xml.avancar();
        }
        self.nota.infnfe.transp.vol.obj.lacres.add();
    }

    fn ler_cobr(&mut self, xml: &mut XmlLeitor) {
        // Y01 - cobr
        while !xml.terminou("cobr") {
            match xml.nome() {
                // Grupo Fatura
                "fat" => {
                    // Y02
                    self.ler_cobr_fat(xml);
                }
                // Grupo Parcelas
                "dup" => {
                    // Y07
                    self.ler_cobr_dup(xml);
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_cobr_fat(&mut self, xml: &mut XmlLeitor) {
        // Y02 - fat
        while !xml.terminou("fat") {
            match xml.nome() {
                "nFat" => {
                    if let Some(valor) = xml.valor() {
                        // Y03
                        self.nota.infnfe.cobr.fat.set_nfat(valor);
                    }
                }
                "vOrig" => {
                    if let Some(valor) = xml.valor() {
                        // Y04
                        self.nota.infnfe.cobr.fat.set_vorig(para_f64(&valor));
                    }
                }
                "vDesc" => {
                    if let Some(valor) = xml.valor() {
                        // Y03
                        self.nota.infnfe.cobr.fat.set_vdesc(para_f64(&valor));
                    }
                }
                "vLiq" => {
                    if let Some(valor) = xml.valor() {
                        // Y04
                        self.nota.infnfe.cobr.fat.set_vliq(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_cobr_dup(&mut self, xml: &mut XmlLeitor) {
        // Y07 - dup
        while !xml.terminou("dup") {
            match xml.nome() {
                "nDup" => {
                    if let Some(valor) = xml.valor() {
                        // Y08
                        self.nota.infnfe.cobr.dup.obj.set_ndup(valor);
                    }
                }
                "dVenc" => {
                    if let Some(valor) = xml.valor() {
                        // Y09
                        self.nota.infnfe.cobr.dup.obj.set_dvenc(ler_data(&valor));
                    }
                }
                "vDup" => {
                    if let Some(valor) = xml.valor() {
                        // Y10
                        self.nota.infnfe.cobr.dup.obj.set_vdup(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
        self.nota.infnfe.cobr.dup.add();
    }

    fn ler_pag(&mut self, xml: &mut XmlLeitor) {
        // YA01 - pag
        while !xml.terminou("pag") {
            match xml.nome() {
                // Grupo Detalhamento do Pagamento
                "detPag" => {
                    // YA01a
                    self.ler_pag_det_pag(xml);
                }
                "vTroco" => {
                    if let Some(valor) = xml.valor() {
                        // YA09
                        self.nota.infnfe.pag.set_vtroco(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_pag_det_pag(&mut self, xml: &mut XmlLeitor) {
        // YA01a - detPag
        while !xml.terminou("detPag") {
            match xml.nome() {
                "indPag" => {
                    if let Some(valor) = xml.valor() {
                        // YA01b
                        self.nota
                            .infnfe
                            .pag
                            .detpag
                            .obj
                            .set_indpag(str_to_ind_pag(&valor));
                    }
                }
                "tPag" => {
                    if let Some(valor) = xml.valor() {
                        // YA02
                        self.nota
                            .infnfe
                            .pag
                            .detpag
                            .obj
                            .set_tpag(str_to_t_pag(&valor));
                    }
                }
                "xPag" => {
                    if let Some(valor) = xml.valor() {
                        // YA02a
                        self.nota.infnfe.pag.detpag.obj.set_xpag(valor);
                    }
                }
                "vPag" => {
                    if let Some(valor) = xml.valor() {
                        // YA03
                        self.nota.infnfe.pag.detpag.obj.set_vpag(para_f64(&valor));
                    }
                }
                "dPag" => {
                    if let Some(valor) = xml.valor() {
                        self.nota.infnfe.pag.detpag.obj.set_dpag(ler_data(&valor));
                    }
                }
                "CNPJPag" => {
                    if let Some(valor) = xml.valor() {
                        self.nota.infnfe.pag.detpag.obj.set_cnpjpag(valor);
                    }
                }
                "UFPag" => {
                    if let Some(valor) = xml.valor() {
                        self.nota.infnfe.pag.detpag.obj.set_ufpag(str_to_uf(&valor));
                    }
                }
                // Grupo de Cartões
                "card" => {
                    // YA04
                    self.ler_pag_det_pag_card(xml);
                }
                _ => {}
            }
            xml.avancar();
        }
        self.nota.infnfe.pag.detpag.add();
    }

    fn ler_pag_det_pag_card(&mut self, xml: &mut XmlLeitor) {
        // YA04 - card
        while !xml.terminou("card") {
            match xml.nome() {
                "tpIntegra" => {
                    if let Some(valor) = xml.valor() {
                        // YA04a
                        self.nota
                            .infnfe
                            .pag
                            .detpag
                            .obj
                            .card
                            .set_tpintegra(str_to_tp_integra(&valor));
                    }
                }
                "CNPJ" => {
                    if let Some(valor) = xml.valor() {
                        // YA05
                        self.nota.infnfe.pag.detpag.obj.card.set_cnpj(valor);
                    }
                }
                "tBand" => {
                    if let Some(valor) = xml.valor() {
                        // YA06
                        self.nota
                            .infnfe
                            .pag
                            .detpag
                            .obj
                            .card
                            .set_tband(str_to_t_band(&valor));
                    }
                }
                "CNPJReceb" => {
                    if let Some(valor) = xml.valor() {
                        self.nota.infnfe.pag.detpag.obj.card.set_cnpjreceb(valor);
                    }
                }
                "idTermPag" => {
                    if let Some(valor) = xml.valor() {
                        self.nota.infnfe.pag.detpag.obj.card.set_idtermpag(valor);
                    }
                }
                "cAut" => {
                    if let Some(valor) = xml.valor() {
                        // YA07
                        self.nota.infnfe.pag.detpag.obj.card.set_caut(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_inf_intermed(&mut self, xml: &mut XmlLeitor) {
        // YB01 - infIntermed
        while !xml.terminou("infIntermed") {
            match xml.nome() {
                "CNPJ" => {
                    if let Some(valor) = xml.valor() {
                        // YB02
                        self.nota.infnfe.infintermed.set_cnpj(valor);
                    }
                }
                "idCadIntTran" => {
                    if let Some(valor) = xml.valor() {
                        // YB03
                        self.nota.infnfe.infintermed.set_idcadinttran(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_inf_adic(&mut self, xml: &mut XmlLeitor) {
        // Z01 - infAdic
        while !xml.terminou("infAdic") {
            match xml.nome() {
                "infAdFisco" => {
                    if let Some(valor) = xml.valor() {
                        // Z02
                        self.nota.infnfe.infadic.set_infadfisco(valor);
                    }
                }
                "infCpl" => {
                    if let Some(valor) = xml.valor() {
                        // Z03
                        self.nota.infnfe.infadic.set_infcpl(valor);
                    }
                }
                // Grupo Campo de uso livre do contribuinte
                "obsCont" => {
                    // Z04
                    self.ler_inf_adic_obs_cont(xml);
                }
                // Grupo Campo de uso livre do Fisco
                "obsFisco" => {
                    // Z07
                    self.ler_inf_adic_obs_fisco(xml);
                }
                // Grupo Processo referenciado
                "procRef" => {
                    // Z10
                    self.ler_inf_adic_proc_ref(xml);
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_inf_adic_obs_cont(&mut self, xml: &mut XmlLeitor) {
        let mut valor;
        // Z04 - obsCont
        while !xml.terminou("obsCont") {
            if xml.tem_atributo("xCampo") {
                // Z05 - atributo do grupo
                self.nota
                    .infnfe
                    .infadic
                    .obscont
                    .obj
                    .set_xcampo(xml.atributo("xCampo"));
            }
            if xml.nome() == "xTexto" {
                // Z06
                valor = xml.ler_texto();
                if !valor.is_empty() {
                    self.nota.infnfe.infadic.obscont.obj.set_xtexto(valor);
                }
            }
            xml.avancar();
        }
        self.nota.infnfe.infadic.obscont.add();
    }

    fn ler_inf_adic_obs_fisco(&mut self, xml: &mut XmlLeitor) {
        let mut valor;
        // Z07 - obsFisco
        while !xml.terminou("obsFisco") {
            if xml.tem_atributo("xCampo") {
                // Z08 - atributo do grupo
                self.nota
                    .infnfe
                    .infadic
                    .obsfisco
                    .obj
                    .set_xcampo(xml.atributo("xCampo"));
            }
            if xml.nome() == "xTexto" {
                // Z09
                valor = xml.ler_texto();
                if !valor.is_empty() {
                    self.nota.infnfe.infadic.obsfisco.obj.set_xtexto(valor);
                }
            }
            xml.avancar();
        }
        self.nota.infnfe.infadic.obsfisco.add();
    }

    fn ler_inf_adic_proc_ref(&mut self, xml: &mut XmlLeitor) {
        // Z10 - procRef
        while !xml.terminou("procRef") {
            match xml.nome() {
                "nProc" => {
                    if let Some(valor) = xml.valor() {
                        // Z11
                        self.nota.infnfe.infadic.procref.obj.set_nproc(valor);
                    }
                }
                "indProc" => {
                    if let Some(valor) = xml.valor() {
                        // Z12
                        self.nota
                            .infnfe
                            .infadic
                            .procref
                            .obj
                            .set_indproc(str_to_ind_proc(&valor));
                    }
                }
                "tpAto" => {
                    if let Some(valor) = xml.valor() {
                        // Z13
                        self.nota
                            .infnfe
                            .infadic
                            .procref
                            .obj
                            .set_tpato(str_to_tp_ato(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
        self.nota.infnfe.infadic.procref.add();
    }

    fn ler_exporta(&mut self, xml: &mut XmlLeitor) {
        // ZA01 - exporta
        while !xml.terminou("exporta") {
            match xml.nome() {
                "UFSaidaPais" => {
                    if let Some(valor) = xml.valor() {
                        // ZA02
                        self.nota.infnfe.exporta.set_ufsaidapais(valor);
                    }
                }
                "xLocExporta" => {
                    if let Some(valor) = xml.valor() {
                        // ZA03
                        self.nota.infnfe.exporta.set_xlocexporta(valor);
                    }
                }
                "xLocDespacho" => {
                    if let Some(valor) = xml.valor() {
                        // ZA04
                        self.nota.infnfe.exporta.set_xlocdespacho(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_compra(&mut self, xml: &mut XmlLeitor) {
        // ZB01 - compra
        while !xml.terminou("compra") {
            match xml.nome() {
                "xNEmp" => {
                    if let Some(valor) = xml.valor() {
                        // ZB02
                        self.nota.infnfe.compra.set_xnemp(valor);
                    }
                }
                "xPed" => {
                    if let Some(valor) = xml.valor() {
                        // ZB03
                        self.nota.infnfe.compra.set_xped(valor);
                    }
                }
                "xCont" => {
                    if let Some(valor) = xml.valor() {
                        // ZB04
                        self.nota.infnfe.compra.set_xcont(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_cana(&mut self, xml: &mut XmlLeitor) {
        // ZC01 - canal
        while !xml.terminou("cana") {
            match xml.nome() {
                "safra" => {
                    if let Some(valor) = xml.valor() {
                        // ZC02
                        self.nota.infnfe.cana.set_safra(valor);
                    }
                }
                "ref" => {
                    if let Some(valor) = xml.valor() {
                        // ZC03
                        self.nota.infnfe.cana.set_ref(valor);
                    }
                }
                // Grupo Fornecimento diário de cana
                "forDia" => {
                    // ZC04
                    self.ler_cana_for_dia(xml);
                }
                "qTotMes" => {
                    if let Some(valor) = xml.valor() {
                        // ZC07
                        self.nota.infnfe.cana.set_qtotmes(para_f64(&valor));
                    }
                }
                "qTotAnt" => {
                    if let Some(valor) = xml.valor() {
                        // ZC08
                        self.nota.infnfe.cana.set_qtotant(para_f64(&valor));
                    }
                }
                "qTotGer" => {
                    if let Some(valor) = xml.valor() {
                        // ZC09
                        self.nota.infnfe.cana.set_qtotger(para_f64(&valor));
                    }
                }
                // Grupo Deduções – Taxas e Contribuições
                "deduc" => {
                    // ZC010
                    self.ler_cana_deduc(xml);
                }
                "vFor" => {
                    if let Some(valor) = xml.valor() {
                        // ZC13
                        self.nota.infnfe.cana.set_vfor(para_f64(&valor));
                    }
                }
                "vTotDed" => {
                    if let Some(valor) = xml.valor() {
                        // ZC14
                        self.nota.infnfe.cana.set_vtotded(para_f64(&valor));
                    }
                }
                "vLiqFor" => {
                    if let Some(valor) = xml.valor() {
                        // ZC15
                        self.nota.infnfe.cana.set_vliqfor(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_cana_for_dia(&mut self, xml: &mut XmlLeitor) {
        let mut valor;
        // ZC04 - forDia
        while !xml.terminou("forDia") {
            if xml.tem_atributo("dia") {
                // ZC05 - atributo do forDia
                self.nota
                    .infnfe
                    .cana
                    .fordia
                    .obj
                    .set_dia(para_int(&xml.atributo("dia")));
            }
            if xml.nome() == "qtde" {
                // ZC06
                valor = xml.ler_texto();
                if !valor.is_empty() {
                    self.nota.infnfe.cana.fordia.obj.set_qtde(para_f64(&valor));
                }
            }
            xml.avancar();
        }
        self.nota.infnfe.cana.fordia.add();
    }

    fn ler_cana_deduc(&mut self, xml: &mut XmlLeitor) {
        // ZC10 - deduc
        while !xml.terminou("deduc") {
            match xml.nome() {
                "xDed" => {
                    if let Some(valor) = xml.valor() {
                        // ZC11
                        self.nota.infnfe.cana.deduc.obj.set_xded(valor);
                    }
                }
                "vDed" => {
                    if let Some(valor) = xml.valor() {
                        // ZC12
                        self.nota.infnfe.cana.deduc.obj.set_vded(para_f64(&valor));
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
        self.nota.infnfe.cana.deduc.add();
    }

    fn ler_inf_resp_tec(&mut self, xml: &mut XmlLeitor) {
        // ZD01 - infRespTec
        while !xml.terminou("infRespTec") {
            match xml.nome() {
                "CNPJ" => {
                    if let Some(valor) = xml.valor() {
                        // ZD02
                        self.nota.infnfe.infresptec.set_cnpj(valor);
                    }
                }
                "xContato" => {
                    if let Some(valor) = xml.valor() {
                        // ZD04
                        self.nota.infnfe.infresptec.set_xcontato(valor);
                    }
                }
                "email" => {
                    if let Some(valor) = xml.valor() {
                        // ZD05
                        self.nota.infnfe.infresptec.set_email(valor);
                    }
                }
                "fone" => {
                    if let Some(valor) = xml.valor() {
                        // ZD06
                        self.nota.infnfe.infresptec.set_fone(valor);
                    }
                }
                "idCSRT" => {
                    if let Some(valor) = xml.valor() {
                        // ZD08
                        self.nota.infnfe.infresptec.set_idcsrt(para_int(&valor));
                    }
                }
                "hashCSRT" => {
                    if let Some(valor) = xml.valor() {
                        // ZD09
                        self.nota.infnfe.infresptec.set_hashcsrt(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }

    fn ler_agropecuario(&mut self, xml: &mut XmlLeitor) {
        while xml.proximo_inicio() {
            match xml.nome() {
                "defensivo" => {
                    self.ler_defensivo(xml);
                }
                "guiaTransito" => {
                    self.ler_guia_transito(xml);
                }
                _ => {
                    xml.pular();
                }
            }
        }
    }

    fn ler_defensivo(&mut self, xml: &mut XmlLeitor) {
        let defensivos = &mut self.nota.infnfe.agropecuario.defensivo;
        while xml.proximo_inicio() {
            match xml.nome() {
                "nReceituario" => {
                    defensivos.obj.set_nreceituario(xml.ler_texto());
                }
                "CPFRespTec" => {
                    defensivos.obj.set_cpfresptec(xml.ler_texto());
                }
                _ => {
                    xml.pular();
                }
            }
        }
        defensivos.add();
    }

    fn ler_guia_transito(&mut self, xml: &mut XmlLeitor) {
        let guia = &mut self.nota.infnfe.agropecuario.guiatransito;
        while xml.proximo_inicio() {
            match xml.nome() {
                "tpGuia" => {
                    guia.set_tpguia(para_int(&xml.ler_texto()));
                }
                "UFGuia" => {
                    guia.set_ufguia(xml.ler_texto());
                }
                "serieGuia" => {
                    guia.set_serieguia(xml.ler_texto());
                }
                "nGuia" => {
                    guia.set_nguia(xml.ler_texto());
                }
                _ => {
                    xml.pular();
                }
            }
        }
    }

    fn ler_inf_nfe_supl(&mut self, xml: &mut XmlLeitor) {
        // ZX01 - infNFeSupl
        while !xml.terminou("infNFeSupl") {
            match xml.nome() {
                "qrCode" => {
                    if let Some(valor) = xml.valor() {
                        // ZX02
                        self.nota.infnfesupl.set_qrcode(valor);
                    }
                }
                "urlChave" => {
                    if let Some(valor) = xml.valor() {
                        // ZX03
                        self.nota.infnfesupl.set_urlchave(valor);
                    }
                }
                _ => {}
            }
            xml.avancar();
        }
    }
}

fn ler_double(xml: &mut XmlLeitor) -> f64 {
    para_f64(&xml.ler_texto())
}

/// gMonoRet e gpBioDiferenca têm o mesmo leiaute nos grupos AdRem e AdValorem de cada tributo.
#[allow(clippy::too_many_arguments)]
fn ler_mono_ret_bio<R, B>(
    xml: &mut XmlLeitor,
    ret: &mut R,
    bio: &mut B,
    campo_ret: &str,
    set_ret: fn(&mut R, f64),
    set_qbcbiocomb: fn(&mut B, f64),
    campo_dif: &str,
    set_dif: fn(&mut B, f64),
) -> bool {
    match xml.nome() {
        "gMonoRet" => {
            while xml.proximo_inicio() {
                if xml.nome() == campo_ret {
                    set_ret(ret, ler_double(xml));
                } else {
                    xml.pular();
                }
            }
            true
        }
        "gpBioDiferenca" => {
            while xml.proximo_inicio() {
                if xml.nome() == "qBCBioComb" {
                    set_qbcbiocomb(bio, ler_double(xml));
                } else if xml.nome() == campo_dif {
                    set_dif(bio, ler_double(xml));
                } else {
                    xml.pular();
                }
            }
            true
        }
        _ => false,
    }
}

fn ler_competencia(xml: &mut XmlLeitor) -> Option<String> {
    ler_data(&xml.ler_texto())
}

fn ler_g_compra_gov(xml: &mut XmlLeitor, grupo: &mut GCompraGov) {
    // BB01
    while xml.proximo_inicio() {
        match xml.nome() {
            "tpEnteGov" => {
                grupo.set_tpentegov(str_to_tp_ente_gov(&xml.ler_texto()));
            }
            "pRedutor" => {
                grupo.set_predutor(ler_double(xml));
            }
            "tpOperGov" => {
                grupo.set_tpopergov(str_to_tp_oper_gov(&xml.ler_texto()));
            }
            "refDFeAnt" => {
                grupo.add_refdfeant(xml.ler_texto());
            }
            _ => {
                xml.pular();
            }
        }
    }
}

fn ler_g_identificacao_adicional(xml: &mut XmlLeitor, grupo: &mut GIdentificacaoAdicional) {
    // C23 / E21
    while xml.proximo_inicio() {
        match xml.nome() {
            "CPFAdicional" => {
                grupo.set_cpfadicional(xml.ler_texto());
            }
            "CNPJAdicional" => {
                grupo.set_cnpjadicional(xml.ler_texto());
            }
            _ => {
                xml.pular();
            }
        }
    }
}

fn ler_g_contranota_pr(xml: &mut XmlLeitor, grupo: &mut GContranotaPR) {
    // C26
    while xml.proximo_inicio() {
        match xml.nome() {
            "cIndOpCN" => {
                grupo.set_cindopcn(str_to_c_ind_op_cn(&xml.ler_texto()));
            }
            _ => {
                xml.pular();
            }
        }
    }
}

fn ler_ident_prod(xml: &mut XmlLeitor, grupo: &mut IdentProd) {
    // LC01
    while xml.proximo_inicio() {
        match xml.nome() {
            "tpIdentProd" => {
                grupo.set_tpidentprod(str_to_tp_ident_prod(&xml.ler_texto()));
            }
            "cIdentProd" => {
                grupo.add_cidentprod(xml.ler_texto());
            }
            "indAutomotor" => {
                grupo.set_indautomotor(str_to_ind_automotor(&xml.ler_texto()));
            }
            _ => {
                xml.pular();
            }
        }
    }
}

/// BC01 (refNFe direto no grupo) e VD01 (cada refNFe dentro de gRefNFe)
fn ler_g_pag_antecipado(xml: &mut XmlLeitor, grupo: &mut GPagAntecipado) {
    while xml.proximo_inicio() {
        match xml.nome() {
            "refNFe" => {
                grupo.add_refnfe(xml.ler_texto());
            }
            "gRefNFe" => {
                // VD02
                ler_g_pag_antecipado(xml, grupo);
            }
            _ => {
                xml.pular();
            }
        }
    }
}

fn ler_dfe_referenciado(xml: &mut XmlLeitor, grupo: &mut DfeReferenciado) {
    // VC01
    while xml.proximo_inicio() {
        match xml.nome() {
            "chaveAcesso" => {
                grupo.set_chaveacesso(xml.ler_texto());
            }
            "nItem" => {
                grupo.set_nitem(para_int(&xml.ler_texto()));
            }
            "indRefPerda" => {
                grupo.set_indrefperda(str_to_ind_ref_perda(&xml.ler_texto()));
            }
            _ => {
                xml.pular();
            }
        }
    }
}

fn ler_is(xml: &mut XmlLeitor, grupo: &mut Is) {
    // UB01
    while xml.proximo_inicio() {
        match xml.nome() {
            "CSTIS" => {
                grupo.set_cstis(xml.ler_texto());
            }
            "cClassTribIS" => {
                grupo.set_cclasstribis(xml.ler_texto());
            }
            "vBCIS" => {
                grupo.set_vbcis(ler_double(xml));
            }
            "pIS" => {
                grupo.set_pis(ler_double(xml));
            }
            "adRemIS" => {
                grupo.set_adremis(ler_double(xml));
            }
            "uTrib" => {
                grupo.set_utrib(xml.ler_texto());
            }
            "qTrib" => {
                grupo.set_qtrib(ler_double(xml));
            }
            "vIS" => {
                grupo.set_vis(ler_double(xml));
            }
            _ => {
                xml.pular();
            }
        }
    }
}

/// gDif, gDevTrib e gRed são comuns a gIBSUF, gIBSMun e gCBS
fn ler_dif_dev_trib_red(
    xml: &mut XmlLeitor,
    g_dif: &mut GDif,
    g_dev_trib: &mut GDevTrib,
    g_red: &mut GRed,
) -> bool {
    match xml.nome() {
        "gDif" => {
            while xml.proximo_inicio() {
                match xml.nome() {
                    "pDif" => {
                        g_dif.set_pdif(ler_double(xml));
                    }
                    "vDif" => {
                        g_dif.set_vdif(ler_double(xml));
                    }
                    _ => {
                        xml.pular();
                    }
                }
            }
            return true;
        }
        "gDevTrib" => {
            while xml.proximo_inicio() {
                match xml.nome() {
                    "pDevTrib" => {
                        g_dev_trib.set_pdevtrib(ler_double(xml));
                    }
                    "vDevTrib" => {
                        g_dev_trib.set_vdevtrib(ler_double(xml));
                    }
                    _ => {
                        xml.pular();
                    }
                }
            }
            return true;
        }
        "gRed" => {
            while xml.proximo_inicio() {
                match xml.nome() {
                    "pRedAliq" => {
                        g_red.set_predaliq(ler_double(xml));
                    }
                    "pAliqEfet" => {
                        g_red.set_paliqefet(ler_double(xml));
                    }
                    _ => {
                        xml.pular();
                    }
                }
            }
            return true;
        }
        _ => {}
    }
    false
}

fn ler_g_ibscbs(xml: &mut XmlLeitor, grupo: &mut GIBSCBS) {
    // UB15
    while xml.proximo_inicio() {
        match xml.nome() {
            "vBC" => {
                grupo.set_vbc(ler_double(xml));
            }
            "vIBS" => {
                grupo.set_vibs(ler_double(xml));
            }
            "gRedBC" => {
                // UB16a
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "vRedBCIBS" => {
                            grupo.gredbc.set_vredbcibs(ler_double(xml));
                        }
                        "vRedBCCBS" => {
                            grupo.gredbc.set_vredbccbs(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gIBSUF" => {
                let uf = &mut grupo.gibsuf;
                while xml.proximo_inicio() {
                    if ler_dif_dev_trib_red(xml, &mut uf.gdif, &mut uf.gdevtrib, &mut uf.gred) {
                        continue;
                    }
                    match xml.nome() {
                        "pIBSUF" => {
                            uf.set_pibsuf(ler_double(xml));
                        }
                        "vIBSUF" => {
                            uf.set_vibsuf(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gIBSMun" => {
                let mun = &mut grupo.gibsmun;
                while xml.proximo_inicio() {
                    if ler_dif_dev_trib_red(xml, &mut mun.gdif, &mut mun.gdevtrib, &mut mun.gred) {
                        continue;
                    }
                    match xml.nome() {
                        "pIBSMun" => {
                            mun.set_pibsmun(ler_double(xml));
                        }
                        "vIBSMun" => {
                            mun.set_vibsmun(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gCBS" => {
                let cbs = &mut grupo.gcbs;
                while xml.proximo_inicio() {
                    if ler_dif_dev_trib_red(xml, &mut cbs.gdif, &mut cbs.gdevtrib, &mut cbs.gred) {
                        continue;
                    }
                    match xml.nome() {
                        "pCBS" => {
                            cbs.set_pcbs(ler_double(xml));
                        }
                        "indTransicao408" => {
                            // UB56a
                            cbs.set_indtransicao408(str_to_ind_transicao408(&xml.ler_texto()));
                        }
                        "vCBS" => {
                            cbs.set_vcbs(ler_double(xml));
                        }
                        "gALCZFMCBS" => {
                            let alc = &mut cbs.galczfmcbs;
                            while xml.proximo_inicio() {
                                match xml.nome() {
                                    "tpALCZFMCBS" => {
                                        alc.set_tpalczfmcbs(str_to_tp_alc_zfm_cbs(
                                            &xml.ler_texto(),
                                        ));
                                    }
                                    "nProcSuframa" => {
                                        alc.set_nprocsuframa(xml.ler_texto());
                                    }
                                    "pAliqEfetRegCBS" => {
                                        alc.set_paliqefetregcbs(ler_double(xml));
                                    }
                                    "vTribRegCBS" => {
                                        alc.set_vtribregcbs(ler_double(xml));
                                    }
                                    _ => {
                                        xml.pular();
                                    }
                                }
                            }
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gTribRegular" => {
                let reg = &mut grupo.gtribregular;
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "CSTReg" => {
                            reg.set_cstreg(xml.ler_texto());
                        }
                        "cClassTribReg" => {
                            reg.set_cclasstribreg(xml.ler_texto());
                        }
                        "pAliqEfetRegIBSUF" => {
                            reg.set_paliqefetregibsuf(ler_double(xml));
                        }
                        "vTribRegIBSUF" => {
                            reg.set_vtribregibsuf(ler_double(xml));
                        }
                        "pAliqEfetRegIBSMun" => {
                            reg.set_paliqefetregibsmun(ler_double(xml));
                        }
                        "vTribRegIBSMun" => {
                            reg.set_vtribregibsmun(ler_double(xml));
                        }
                        "pAliqEfetRegCBS" => {
                            reg.set_paliqefetregcbs(ler_double(xml));
                        }
                        "vTribRegCBS" => {
                            reg.set_vtribregcbs(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gTribCompraGov" => {
                let gov = &mut grupo.gtribcompragov;
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "pAliqIBSUF" => {
                            gov.set_paliqibsuf(ler_double(xml));
                        }
                        "vTribIBSUF" => {
                            gov.set_vtribibsuf(ler_double(xml));
                        }
                        "pAliqIBSMun" => {
                            gov.set_paliqibsmun(ler_double(xml));
                        }
                        "vTribIBSMun" => {
                            gov.set_vtribibsmun(ler_double(xml));
                        }
                        "pAliqCBS" => {
                            gov.set_paliqcbs(ler_double(xml));
                        }
                        "vTribCBS" => {
                            gov.set_vtribcbs(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            _ => {
                xml.pular();
            }
        }
    }
}

fn ler_gibs_mono_ad_rem(xml: &mut XmlLeitor, grupo: &mut GIBSMonoAdRem) {
    // UB85a
    while xml.proximo_inicio() {
        if ler_mono_ret_bio(
            xml,
            &mut grupo.gmonoret,
            &mut grupo.gpbiodiferenca,
            "vIBSMonoRet",
            GIBSMonoRet::set_vibsmonoret,
            GIBSpBioDiferenca::set_qbcbiocomb,
            "vIBSDiferenca",
            GIBSpBioDiferenca::set_vibsdiferenca,
        ) {
            continue;
        }
        match xml.nome() {
            "gMonoPadrao" => {
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "qBCMono" => {
                            grupo.gmonopadrao.set_qbcmono(ler_double(xml));
                        }
                        "adRemIBS" => {
                            grupo.gmonopadrao.set_adremibs(ler_double(xml));
                        }
                        "vIBSMono" => {
                            grupo.gmonopadrao.set_vibsmono(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gMonoReten" => {
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "qBCMonoReten" => {
                            grupo.gmonoreten.set_qbcmonoreten(ler_double(xml));
                        }
                        "adRemIBSReten" => {
                            grupo.gmonoreten.set_adremibsreten(ler_double(xml));
                        }
                        "vIBSMonoReten" => {
                            grupo.gmonoreten.set_vibsmonoreten(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            _ => {
                xml.pular();
            }
        }
    }
}

fn ler_gibs_mono_ad_valorem(xml: &mut XmlLeitor, grupo: &mut GIBSMonoAdValorem) {
    // UB90
    while xml.proximo_inicio() {
        if ler_mono_ret_bio(
            xml,
            &mut grupo.gmonoret,
            &mut grupo.gpbiodiferenca,
            "vIBSMonoRet",
            GIBSMonoRet::set_vibsmonoret,
            GIBSpBioDiferenca::set_qbcbiocomb,
            "vIBSDiferenca",
            GIBSpBioDiferenca::set_vibsdiferenca,
        ) {
            continue;
        }
        match xml.nome() {
            "gMonoPadrao" => {
                let p = &mut grupo.gmonopadrao;
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "vBCMono" => {
                            p.set_vbcmono(ler_double(xml));
                        }
                        "pAliqMonoUF" => {
                            p.set_paliqmonouf(ler_double(xml));
                        }
                        "vIBSMonoUF" => {
                            p.set_vibsmonouf(ler_double(xml));
                        }
                        "pAliqMonoMun" => {
                            p.set_paliqmonomun(ler_double(xml));
                        }
                        "vIBSMonoMun" => {
                            p.set_vibsmonomun(ler_double(xml));
                        }
                        "vIBSMono" => {
                            p.set_vibsmono(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gMonoReten" => {
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "vBCMonoReten" => {
                            grupo.gmonoreten.set_vbcmonoreten(ler_double(xml));
                        }
                        "pAliqMonoReten" => {
                            grupo.gmonoreten.set_paliqmonoreten(ler_double(xml));
                        }
                        "vIBSMonoReten" => {
                            grupo.gmonoreten.set_vibsmonoreten(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            _ => {
                xml.pular();
            }
        }
    }
}

fn ler_gcbs_mono_ad_rem(xml: &mut XmlLeitor, grupo: &mut GCBSMonoAdRem) {
    // UB95a
    while xml.proximo_inicio() {
        if ler_mono_ret_bio(
            xml,
            &mut grupo.gmonoret,
            &mut grupo.gpbiodiferenca,
            "vCBSMonoRet",
            GCBSMonoRet::set_vcbsmonoret,
            GCBSpBioDiferenca::set_qbcbiocomb,
            "vCBSDiferenca",
            GCBSpBioDiferenca::set_vcbsdiferenca,
        ) {
            continue;
        }
        match xml.nome() {
            "gMonoPadrao" => {
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "qBCMono" => {
                            grupo.gmonopadrao.set_qbcmono(ler_double(xml));
                        }
                        "adRemCBS" => {
                            grupo.gmonopadrao.set_adremcbs(ler_double(xml));
                        }
                        "vCBSMono" => {
                            grupo.gmonopadrao.set_vcbsmono(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gMonoReten" => {
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "qBCMonoReten" => {
                            grupo.gmonoreten.set_qbcmonoreten(ler_double(xml));
                        }
                        "adRemCBSReten" => {
                            grupo.gmonoreten.set_adremcbsreten(ler_double(xml));
                        }
                        "vCBSMonoReten" => {
                            grupo.gmonoreten.set_vcbsmonoreten(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            _ => {
                xml.pular();
            }
        }
    }
}

fn ler_gcbs_mono_ad_valorem(xml: &mut XmlLeitor, grupo: &mut GCBSMonoAdValorem) {
    // UB100
    while xml.proximo_inicio() {
        if ler_mono_ret_bio(
            xml,
            &mut grupo.gmonoret,
            &mut grupo.gpbiodiferenca,
            "vCBSMonoRet",
            GCBSMonoRet::set_vcbsmonoret,
            GCBSpBioDiferenca::set_qbcbiocomb,
            "vCBSDiferenca",
            GCBSpBioDiferenca::set_vcbsdiferenca,
        ) {
            continue;
        }
        match xml.nome() {
            "gMonoPadrao" => {
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "vBCMono" => {
                            grupo.gmonopadrao.set_vbcmono(ler_double(xml));
                        }
                        "pAliqMonoCBS" => {
                            grupo.gmonopadrao.set_paliqmonocbs(ler_double(xml));
                        }
                        "vCBSMono" => {
                            grupo.gmonopadrao.set_vcbsmono(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gMonoReten" => {
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "vBCMonoReten" => {
                            grupo.gmonoreten.set_vbcmonoreten(ler_double(xml));
                        }
                        "pAliqMonoReten" => {
                            grupo.gmonoreten.set_paliqmonoreten(ler_double(xml));
                        }
                        "vCBSMonoReten" => {
                            grupo.gmonoreten.set_vcbsmonoreten(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            _ => {
                xml.pular();
            }
        }
    }
}

fn ler_g_ibscbs_mono(xml: &mut XmlLeitor, grupo: &mut GIBSCBSMono) {
    // UB84
    while xml.proximo_inicio() {
        match xml.nome() {
            "gIBSMonoAdRem" => {
                ler_gibs_mono_ad_rem(xml, &mut grupo.gibsmonoadrem);
            }
            "gIBSMonoAdValorem" => {
                ler_gibs_mono_ad_valorem(xml, &mut grupo.gibsmonoadvalorem);
            }
            "gCBSMonoAdRem" => {
                ler_gcbs_mono_ad_rem(xml, &mut grupo.gcbsmonoadrem);
            }
            "gCBSMonoAdValorem" => {
                ler_gcbs_mono_ad_valorem(xml, &mut grupo.gcbsmonoadvalorem);
            }
            "vTotIBSMonoItem" => {
                grupo.set_vtotibsmonoitem(ler_double(xml));
            }
            "vTotCBSMonoItem" => {
                grupo.set_vtotcbsmonoitem(ler_double(xml));
            }
            _ => {
                xml.pular();
            }
        }
    }
}

fn ler_g_cred_pres(xml: &mut XmlLeitor, grupo: &mut GCredPres) {
    // UB123 / UB127
    while xml.proximo_inicio() {
        match xml.nome() {
            "pCredPres" => {
                grupo.set_pcredpres(ler_double(xml));
            }
            "vCredPres" => {
                grupo.set_vcredpres(ler_double(xml));
            }
            "vCredPresCondSus" => {
                grupo.set_vcredprescondsus(ler_double(xml));
            }
            _ => {
                xml.pular();
            }
        }
    }
}

fn ler_g_trib_sn(xml: &mut XmlLeitor, grupo: &mut GTribSN) {
    // UB115a
    while xml.proximo_inicio() {
        match xml.nome() {
            "gIBSSN" => {
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "pIBSSN" => {
                            grupo.gibssn.set_pibssn(ler_double(xml));
                        }
                        "vIBSSN" => {
                            grupo.gibssn.set_vibssn(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gCBSSN" => {
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "pCBSSN" => {
                            grupo.gcbssn.set_pcbssn(ler_double(xml));
                        }
                        "vCBSSN" => {
                            grupo.gcbssn.set_vcbssn(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            _ => {
                xml.pular();
            }
        }
    }
}

fn ler_ibscbs(xml: &mut XmlLeitor, grupo: &mut IbsCbs) {
    // UB12
    while xml.proximo_inicio() {
        match xml.nome() {
            "CST" => {
                grupo.set_cst(xml.ler_texto());
            }
            "cClassTrib" => {
                grupo.set_cclasstrib(xml.ler_texto());
            }
            "indDoacao" => {
                grupo.set_inddoacao(str_to_ind_doacao(&xml.ler_texto()));
            }
            "gIBSCBS" => {
                ler_g_ibscbs(xml, &mut grupo.gibscbs);
            }
            "gIBSCBSMono" => {
                ler_g_ibscbs_mono(xml, &mut grupo.gibscbsmono);
            }
            "gTransfCred" => {
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "competApur" => {
                            grupo.gtransfcred.set_competapur(ler_competencia(xml));
                        }
                        "vIBS" => {
                            grupo.gtransfcred.set_vibs(ler_double(xml));
                        }
                        "vCBS" => {
                            grupo.gtransfcred.set_vcbs(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gAjusteCompet" => {
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "competApur" => {
                            grupo.gajustecompet.set_competapur(ler_competencia(xml));
                        }
                        "vIBS" => {
                            grupo.gajustecompet.set_vibs(ler_double(xml));
                        }
                        "vCBS" => {
                            grupo.gajustecompet.set_vcbs(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gTribSN" => {
                ler_g_trib_sn(xml, &mut grupo.gtribsn);
            }
            "gEstornoCred" => {
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "vIBSEstCred" => {
                            grupo.gestornocred.set_vibsestcred(ler_double(xml));
                        }
                        "vCBSEstCred" => {
                            grupo.gestornocred.set_vcbsestcred(ler_double(xml));
                        }
                        "dPerda" => {
                            // UB118a
                            grupo.gestornocred.set_dperda(ler_data(&xml.ler_texto()));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gCredPresOper" => {
                let cp = &mut grupo.gcredpresoper;
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "vBCCredPres" => {
                            cp.set_vbccredpres(ler_double(xml));
                        }
                        "cCredPres" => {
                            cp.set_ccredpres(xml.ler_texto());
                        }
                        "xDecPag" => {
                            // UB122a
                            cp.set_xdecpag(xml.ler_texto());
                        }
                        "gIBSCredPres" => {
                            ler_g_cred_pres(xml, &mut cp.gibscredpres);
                        }
                        "gCBSCredPres" => {
                            ler_g_cred_pres(xml, &mut cp.gcbscredpres);
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gCredPresIBSZFM" => {
                let zfm = &mut grupo.gcredpresibszfm;
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "competApur" => {
                            zfm.set_competapur(ler_competencia(xml));
                        }
                        "tpCredPresIBSZFM" => {
                            zfm.set_tpcredpresibszfm(str_to_tp_cred_pres_ibs_zfm(&xml.ler_texto()));
                        }
                        "vCredPresIBSZFM" => {
                            zfm.set_vcredpresibszfm(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            _ => {
                xml.pular();
            }
        }
    }
}

fn ler_is_tot(xml: &mut XmlLeitor, grupo: &mut IsTot) {
    // W31
    while xml.proximo_inicio() {
        match xml.nome() {
            "vIS" => {
                grupo.set_vis(ler_double(xml));
            }
            _ => {
                xml.pular();
            }
        }
    }
}

fn ler_ibscbs_tot(xml: &mut XmlLeitor, grupo: &mut IbsCbsTot) {
    // W34
    while xml.proximo_inicio() {
        match xml.nome() {
            "vBCIBSCBS" => {
                grupo.set_vbcibscbs(ler_double(xml));
            }
            "gIBS" => {
                let ibs = &mut grupo.gibs;
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "gIBSUF" => {
                            while xml.proximo_inicio() {
                                match xml.nome() {
                                    "vDif" => {
                                        ibs.gibsuf.set_vdif(ler_double(xml));
                                    }
                                    "vDevTrib" => {
                                        ibs.gibsuf.set_vdevtrib(ler_double(xml));
                                    }
                                    "vIBSUF" => {
                                        ibs.gibsuf.set_vibsuf(ler_double(xml));
                                    }
                                    _ => {
                                        xml.pular();
                                    }
                                }
                            }
                        }
                        "gIBSMun" => {
                            while xml.proximo_inicio() {
                                match xml.nome() {
                                    "vDif" => {
                                        ibs.gibsmun.set_vdif(ler_double(xml));
                                    }
                                    "vDevTrib" => {
                                        ibs.gibsmun.set_vdevtrib(ler_double(xml));
                                    }
                                    "vIBSMun" => {
                                        ibs.gibsmun.set_vibsmun(ler_double(xml));
                                    }
                                    _ => {
                                        xml.pular();
                                    }
                                }
                            }
                        }
                        "vIBS" => {
                            ibs.set_vibs(ler_double(xml));
                        }
                        "vCredPres" => {
                            ibs.set_vcredpres(ler_double(xml));
                        }
                        "vCredPresCondSus" => {
                            ibs.set_vcredprescondsus(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gCBS" => {
                let cbs = &mut grupo.gcbs;
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "vDif" => {
                            cbs.set_vdif(ler_double(xml));
                        }
                        "vDevTrib" => {
                            cbs.set_vdevtrib(ler_double(xml));
                        }
                        "vCBS" => {
                            cbs.set_vcbs(ler_double(xml));
                        }
                        "vCredPres" => {
                            cbs.set_vcredpres(ler_double(xml));
                        }
                        "vCredPresCondSus" => {
                            cbs.set_vcredprescondsus(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gMono" => {
                let mono = &mut grupo.gmono;
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "vIBSMono" => {
                            mono.set_vibsmono(ler_double(xml));
                        }
                        "vCBSMono" => {
                            mono.set_vcbsmono(ler_double(xml));
                        }
                        "vIBSMonoReten" => {
                            mono.set_vibsmonoreten(ler_double(xml));
                        }
                        "vCBSMonoReten" => {
                            mono.set_vcbsmonoreten(ler_double(xml));
                        }
                        "vIBSMonoRet" => {
                            mono.set_vibsmonoret(ler_double(xml));
                        }
                        "vCBSMonoRet" => {
                            mono.set_vcbsmonoret(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gTribSN" => {
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "vIBSSN" => {
                            grupo.gtribsn.set_vibssn(ler_double(xml));
                        }
                        "vCBSSN" => {
                            grupo.gtribsn.set_vcbssn(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            "gEstornoCred" => {
                while xml.proximo_inicio() {
                    match xml.nome() {
                        "vIBSEstCred" => {
                            grupo.gestornocred.set_vibsestcred(ler_double(xml));
                        }
                        "vCBSEstCred" => {
                            grupo.gestornocred.set_vcbsestcred(ler_double(xml));
                        }
                        _ => {
                            xml.pular();
                        }
                    }
                }
            }
            _ => {
                xml.pular();
            }
        }
    }
}
