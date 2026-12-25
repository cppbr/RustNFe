use super::wsnfe::validar;
use super::xmlwrite::{
    XmlWrite, emissao_offline, inf_nfe_supl_offline_v2, inf_nfe_supl_offline_v3,
};
use super::{ConfigNFe, InfNFe, InfNFeSupl, ProtNFe};
use crate::base::assinatura::{assinar_xml, remover_filhos};
use crate::base::convdf::{ModeloDF, UF, int_to_uf, modelo_df_to_str};
use crate::base::utilitario::{cpf_valido, dv_modulo11, extrair, formatar_data};
use crate::convnf::{
    FinNFe, IdDest, IndFinal, IndPres, ProcEmi, TpEmis, TpImp, TpNF, VersaoQrCodeNF,
    tp_emis_to_str, versao_nf_to_str,
};

/// Representa uma nota fiscal eletrônica individual.
#[derive(Debug, Clone, Default)]
pub struct Nfe {
    chave_acesso: String,
    xml_original: String,
    xml_assinado: String,
    xml_autorizado: String,
    erro: String,

    pub infnfe: InfNFe,
    pub protnfe: ProtNFe,
    pub infnfesupl: InfNFeSupl,
}

impl Nfe {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn chnfe(&self) -> &str {
        &self.chave_acesso
    }

    pub fn set_chnfe(&mut self, chave: impl Into<String>) {
        self.chave_acesso = chave.into();
    }

    pub fn erro(&self) -> &str {
        &self.erro
    }

    pub fn xml_original(&self) -> &str {
        &self.xml_original
    }

    pub fn xml_assinado(&self) -> &str {
        &self.xml_assinado
    }

    pub fn xml_autorizado(&self) -> &str {
        &self.xml_autorizado
    }

    pub fn set_xml_autorizado(&mut self, xml: impl Into<String>) {
        self.xml_autorizado = xml.into();
    }

    pub(crate) fn set_xml_original(&mut self, xml: impl Into<String>) {
        self.xml_original = xml.into();
    }

    pub(crate) fn set_xml_assinado(&mut self, xml: impl Into<String>) {
        self.xml_assinado = xml.into();
    }

    /// Gera a chave de acesso e o XML da nota. Descarta o que tinha sido gerado, assinado ou
    /// autorizado antes. Em caso de falha, o motivo fica em [`Self::erro`].
    pub fn gerar_xml(&mut self, config: &ConfigNFe) -> bool {
        self.erro.clear();
        self.xml_original.clear();
        self.xml_assinado.clear();
        self.xml_autorizado.clear();
        self.protnfe.clear();
        self.infnfesupl.clear();
        match self.gerar(config) {
            Ok(xml) => {
                self.xml_original = xml;
                true
            }
            Err(erro) => {
                self.erro = erro;
                false
            }
        }
    }

    /// Assina o XML da nota. Em caso de falha, o motivo fica em [`Self::erro`].
    ///
    /// Em uma nota carregada já assinada, a assinatura anterior é substituída.
    pub fn assinar_xml(&mut self, config: &ConfigNFe) -> bool {
        self.erro.clear();
        self.xml_assinado.clear();
        self.infnfesupl.clear();
        match self.assinar(config) {
            Ok(xml) => {
                self.xml_assinado = xml;
                true
            }
            Err(erro) => {
                self.erro = erro;
                false
            }
        }
    }

    fn assinar(&mut self, config: &ConfigNFe) -> Result<String, String> {
        if !config.certificado.carregado() {
            return Err("Carregue o certificado digital antes de assinar a nota.".into());
        }
        let ide = &self.infnfe.ide;
        let usa_qr_code = ide.r#mod() == ModeloDF::NFCe || ide.usa_danfe_simplificado_tipo2();
        let versao = XmlWrite::versao_qr_code(&self.infnfe, config);
        let offline = usa_qr_code && emissao_offline(versao, ide.tpemis());

        // Na emissão off-line, o suplemento depende da assinatura e é refeito com ela.
        let descartar: &[&str] = if offline {
            &["Signature", "infNFeSupl"]
        } else {
            &["Signature"]
        };
        let original = remover_filhos(&self.xml_original, descartar)?;
        let id = format!("NFe{}", self.chave_acesso);
        let mut xml = assinar_xml(&original, "infNFe", &id, &config.certificado)?;
        if offline {
            let suplemento = if versao == VersaoQrCodeNF::V300 {
                inf_nfe_supl_offline_v3(&self.chave_acesso, &self.infnfe, &config.certificado)?
            } else {
                let digest = extrair(&xml, "<DigestValue>", "</DigestValue>");
                let digest = digest
                    .trim_start_matches("<DigestValue>")
                    .trim_end_matches("</DigestValue>");
                inf_nfe_supl_offline_v2(&self.chave_acesso, &self.infnfe, config, digest)?
            };
            // O suplemento fica antes da assinatura, que é o último elemento da nota.
            let posicao = xml
                .rfind("<Signature ")
                .ok_or("A nota assinada não contém a assinatura.")?;
            xml.insert_str(posicao, &suplemento);
        }
        if usa_qr_code {
            self.infnfesupl.ler_trecho(&xml)?;
        }
        Ok(xml)
    }

    /// Valida o XML assinado pelo schema. Em caso de falha, o motivo fica em [`Self::erro`].
    pub fn validar_xml(&mut self, config: &ConfigNFe) -> bool {
        let schema = format!("nfe_v{}.xsd", versao_nf_to_str(config.versao()));
        self.erro = validar(config, &self.xml_assinado, &schema)
            .err()
            .unwrap_or_default();
        self.erro.is_empty()
    }

    fn gerar(&mut self, config: &ConfigNFe) -> Result<String, String> {
        self.gerar_chave_acesso()?;
        let divergencias = config.tabela_class_trib.validar(&self.infnfe);
        if !divergencias.is_empty() {
            return Err(divergencias);
        }
        XmlWrite::new(&self.infnfe, config).gerar()
    }

    fn gerar_chave_acesso(&mut self) -> Result<(), String> {
        self.chave_acesso.clear();
        self.infnfe.set_id("");
        self.infnfe.ide.set_cdv("");
        validar_emissao(&self.infnfe)?;

        let ide = &self.infnfe.ide;
        let emit = &self.infnfe.emit;
        let usa_cnpj = !emit.cnpj().is_empty();
        let documento = if usa_cnpj {
            emit.cnpj().to_string()
        } else {
            format!("{:0>14}", emit.cpf())
        };
        let mut chave = format!(
            "{:02}{}{documento}{}{:03}{:09}{}{:08}",
            ide.cuf(),
            formatar_data(ide.dhemi(), "yyMM"),
            modelo_df_to_str(ide.r#mod()),
            ide.serie(),
            ide.nnf(),
            tp_emis_to_str(ide.tpemis()),
            ide.cnf(),
        );
        // A chave sem o DV admite letras apenas nas 12 primeiras posições do CNPJ.
        let valida = chave.len() == 43
            && documento.len() == 14
            && chave.bytes().enumerate().all(|(i, byte)| {
                byte.is_ascii_digit()
                    || (usa_cnpj && (6..18).contains(&i) && byte.is_ascii_uppercase())
            });
        if !valida {
            return Err(format!(
                "Chave de acesso inválida ({chave}): verifique cUF, dhEmi, CNPJ/CPF do emitente, \
                 mod, serie, nNF, tpEmis e cNF."
            ));
        }
        let cdv = dv_modulo11(&chave).to_string();
        chave.push_str(&cdv);
        self.infnfe.ide.set_cdv(cdv);
        self.infnfe.set_id(format!("NFe{chave}"));
        self.chave_acesso = chave;
        Ok(())
    }
}

fn exigir(condicao: bool, mensagem: &str) -> Result<(), String> {
    if condicao {
        Ok(())
    } else {
        Err(mensagem.into())
    }
}

fn validar_emissao(infnfe: &InfNFe) -> Result<(), String> {
    let ide = &infnfe.ide;
    let nfe = ide.r#mod() == ModeloDF::NFe;
    if ide.usa_danfe_simplificado_tipo2() {
        validar_emissao_tipo2(infnfe)?;
    } else {
        exigir(
            ide.tpimp() != TpImp::SimplificadoTipo2,
            "DANFE Simplificado Tipo 2 é exclusivo da NF-e modelo 55.",
        )?;
        exigir(
            !nfe || ide.tpemis() != TpEmis::ContingenciaOffline,
            "NF-e em contingência off-line exige DANFE Simplificado Tipo 2 (B22-10).",
        )?;
        if !nfe {
            validar_emissao_nfce(infnfe)?;
        }
    }
    // NT 2026.007 (RV C17-11): a NF-e sem emit/IE é autorizada somente na SVRS, inclusive pelas
    // SVC (rejeição 166). A SVRS normal não aceita tpEmis 6/7, então não há contingência SVC.
    let svc = matches!(
        ide.tpemis(),
        TpEmis::ContingenciaSvcan | TpEmis::ContingenciaSvcrs
    );
    exigir(
        !(nfe && svc && infnfe.emit.ie().trim().is_empty()),
        "NF-e de contribuinte exclusivo do IBS/CBS (sem IE) não admite contingência SVC: a \
         autorização é somente na SVRS (NT 2026.007, C17-11).",
    )
}

fn validar_emissao_nfce(infnfe: &InfNFe) -> Result<(), String> {
    let ide = &infnfe.ide;
    let (processo, tipo) = (ide.procemi(), ide.tpemis());
    let sc = int_to_uf(ide.cuf()) == UF::SC;
    let avulsa = matches!(processo, ProcEmi::AvulsaFisco | ProcEmi::AvulsaContribuinte);
    let nff = tipo == TpEmis::RegimeEspecialNffNaoUsarEste;

    let tipo_avulsa = matches!(
        tipo,
        TpEmis::Normal | TpEmis::ContingenciaSvcan | TpEmis::ContingenciaSvcrs
    ) || (sc && tipo == TpEmis::CONTINGENCIA_NFCE);
    exigir(
        !avulsa || tipo_avulsa,
        "Tipo de emissão incompatível com a emissão pelo Fisco (B26-30).",
    )?;
    exigir(
        nff || processo == ProcEmi::AplicativoContribuinte || (sc && avulsa),
        "Processo de emissão incompatível com a NFC-e (B26-50).",
    )?;

    let cpf = infnfe.emit.cpf();
    if cpf.is_empty() {
        return Ok(());
    }
    exigir(
        infnfe.emit.cnpj().is_empty(),
        "Informe apenas o CPF ou o CNPJ do emitente da NFC-e.",
    )?;
    exigir(
        cpf_valido(cpf),
        "CPF do emitente da NFC-e inválido (C02a-20).",
    )?;

    let serie = ide.serie();
    let serie_valida = if avulsa {
        (processo == ProcEmi::AvulsaFisco && (890..=899).contains(&serie))
            || (910..=919).contains(&serie)
    } else {
        (920..=969).contains(&serie)
    };
    exigir(
        nff || serie_valida,
        "Série incompatível com o CPF e o processo de emissão da NFC-e (C02a-10).",
    )
}

fn validar_emissao_tipo2(infnfe: &InfNFe) -> Result<(), String> {
    let ide = &infnfe.ide;
    let dest = &infnfe.dest;
    let identificado =
        !dest.cnpj().is_empty() || !dest.cpf().is_empty() || !dest.idestrangeiro().is_empty();
    exigir(
        ide.dhsaient().is_none(),
        "NF-e com DANFE Simplificado Tipo 2 não admite data de entrada/saída (B10-10).",
    )?;
    exigir(
        ide.tpnf() == TpNF::Saida && ide.iddest() == IdDest::Interna,
        "NF-e com DANFE Simplificado Tipo 2 exige operação interna de saída (B11-10 e B11a-10).",
    )?;
    exigir(
        ide.finnfe() == FinNFe::Normal && ide.indfinal() == IndFinal::ConsumidorFinal,
        "NF-e com DANFE Simplificado Tipo 2 exige finalidade normal e consumidor final (B25-20 e \
         B25a-10).",
    )?;
    exigir(
        matches!(
            ide.indpres(),
            IndPres::Presencial
                | IndPres::EntregaDomicilio
                | IndPres::PresencialForaEstabelecimento
        ),
        "Indicador de presença incompatível com DANFE Simplificado Tipo 2 (B25b-20).",
    )?;
    exigir(
        ide.indpres() != IndPres::EntregaDomicilio || identificado,
        "Identifique o destinatário na operação com entrega (E01-20).",
    )?;
    exigir(
        ide.nfref.is_empty(),
        "NF-e com DANFE Simplificado Tipo 2 não pode referenciar documento fiscal (BA01-10).",
    )?;
    exigir(
        identificado,
        "NF-e com DANFE Simplificado Tipo 2 exige a identificação do destinatário (rejeição 719).",
    )
}
