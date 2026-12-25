// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::env_evento::{montar_lote, montar_processado, salvar_processado, transmitir};
use crate::base::assinatura::assinar_xml;
use crate::base::convdf::{modelo_df_to_str, tp_amb_to_str};
use crate::base::utilitario::{
    FormatoData, agora, chave_valida, cpf_valido, data_para_str, extrair, formato_de_chave, mid,
    para_int, zeros_a_esquerda,
};
use crate::base::xml::XmlEscritor;
use crate::convnf::{TpEvento, tp_evento_to_str};
use crate::rust_nfe::wsnfe::{codigo_uf, validar};
use crate::rust_nfe::xmlwrite::NAMESPACE_NFE;
use crate::rust_nfe::{ConfigNFe, RetEnvEvento, RetEventoCancNFe};

/// Cancelamento (110111) e cancelamento por substituição da NFC-e (110112).
#[derive(Debug, Clone, Default)]
pub struct CancNFe {
    pub retorno: RetEventoCancNFe,
    tpevento: TpEvento,
    cnpj: String,
    cpf: String,
    chnfe: String,
    dhevento: Option<String>,
    nprot: String,
    xjust: String,
    chnferef: String,
    veraplic: String,
    id: String,
    erro: String,
    xml_original: String,
    xml_assinado: String,
    versao: String,
}

impl CancNFe {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Sem informar, o tipo é TpEvento::Cancelamento.
    pub fn tpevento(&self) -> TpEvento {
        self.tpevento
    }

    pub fn set_tpevento(&mut self, tpevento: TpEvento) {
        self.tpevento = tpevento;
    }

    pub fn cnpj(&self) -> &str {
        &self.cnpj
    }

    pub fn set_cnpj(&mut self, cnpj: impl Into<String>) {
        self.cnpj = cnpj.into();
    }

    pub fn cpf(&self) -> &str {
        &self.cpf
    }

    pub fn set_cpf(&mut self, cpf: impl Into<String>) {
        self.cpf = cpf.into();
    }

    pub fn chnfe(&self) -> &str {
        &self.chnfe
    }

    pub fn set_chnfe(&mut self, chnfe: impl Into<String>) {
        self.chnfe = chnfe.into();
    }

    /// Sem informar, usa o horário do envio.
    pub fn dhevento(&self) -> Option<&str> {
        self.dhevento.as_deref()
    }

    pub fn set_dhevento(&mut self, dhevento: Option<String>) {
        self.dhevento = dhevento;
    }

    pub fn nprot(&self) -> &str {
        &self.nprot
    }

    pub fn set_nprot(&mut self, nprot: impl Into<String>) {
        self.nprot = nprot.into();
    }

    pub fn xjust(&self) -> &str {
        &self.xjust
    }

    pub fn set_xjust(&mut self, xjust: impl Into<String>) {
        self.xjust = xjust.into();
    }

    /// Exclusivos do cancelamento por substituição.
    pub fn chnferef(&self) -> &str {
        &self.chnferef
    }

    pub fn set_chnferef(&mut self, chnferef: impl Into<String>) {
        self.chnferef = chnferef.into();
    }

    pub fn veraplic(&self) -> &str {
        &self.veraplic
    }

    pub fn set_veraplic(&mut self, veraplic: impl Into<String>) {
        self.veraplic = veraplic.into();
    }

    pub fn versao(&self) -> &str {
        &self.versao
    }

    pub fn set_versao(&mut self, versao: impl Into<String>) {
        self.versao = versao.into();
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn xml_original(&self) -> &str {
        &self.xml_original
    }

    pub fn xml_assinado(&self) -> &str {
        &self.xml_assinado
    }

    pub fn erro(&self) -> &str {
        &self.erro
    }

    fn substituicao(&self) -> bool {
        self.tpevento == TpEvento::CancelamentoSubstituicao
    }

    /// Gera, assina, valida e envia o cancelamento.
    ///
    /// `true` indica que a SEFAZ respondeu. O cancelamento foi homologado com `retorno.cstat()`
    /// igual a 135 ou 155.
    pub fn cancelar(&mut self, config: &ConfigNFe, id_lote: i32) -> bool {
        self.erro = self.enviar(config, id_lote).err().unwrap_or_default();
        self.erro.is_empty()
    }

    fn enviar(&mut self, config: &ConfigNFe, id_lote: i32) -> Result<(), String> {
        self.retorno.clear();
        let xml = self.gerar(config, id_lote)?;
        let mut lote = RetEnvEvento::default();
        let resposta = transmitir(config, self.tpevento, "", &xml, &mut lote)?;
        self.tratar_retorno(config, lote, resposta)
    }

    fn schema(&self, prefixo: &str) -> String {
        let tipo = if self.substituicao() {
            "CancSubst"
        } else {
            "CancNFe"
        };
        format!("{prefixo}{tipo}_v{}.xsd", self.versao)
    }

    fn gerar(&mut self, config: &ConfigNFe, id_lote: i32) -> Result<String, String> {
        self.xml_original.clear();
        self.xml_assinado.clear();
        if id_lote < 0 {
            return Err("O identificador do lote não pode ser negativo.".into());
        }
        let uf = codigo_uf(config)?;
        self.preparar(config, uf)?;
        if !config.certificado.carregado() {
            return Err("Carregue o certificado digital antes de cancelar a NF-e/NFC-e.".into());
        }
        self.xml_original = self.escrever(config, uf);
        self.xml_assinado = assinar_xml(
            &self.xml_original,
            "infEvento",
            &self.id,
            &config.certificado,
        )?;
        let evento = extrair(&self.xml_assinado, "<evento", "</evento>");
        let xml = montar_lote(&self.versao, id_lote, &evento);
        validar(config, &xml, &self.schema("envEvento"))?;
        Ok(xml)
    }

    fn preparar(&mut self, config: &ConfigNFe, uf: i32) -> Result<(), String> {
        if self.versao.is_empty() {
            self.versao = "1.00".into();
        }
        if self.tpevento == TpEvento::None {
            self.tpevento = TpEvento::Cancelamento;
        }
        let chave = self.chnfe.as_str();
        let modelo = mid(chave, 20, 2);
        let erro = if self.tpevento != TpEvento::Cancelamento && !self.substituicao() {
            Some(
                "CancNFe aceita somente cancelamento (110111) ou cancelamento por substituição \
                 (110112).",
            )
        } else if self.versao != "1.00" {
            Some("Cancelamento exige a versão 1.00.")
        } else if !formato_de_chave(chave) {
            Some(
                "Informe a chave da NF-e/NFC-e com 44 posições, com letras permitidas apenas no \
                 CNPJ.",
            )
        } else if !chave_valida(chave) {
            Some("Informe uma chave da NF-e/NFC-e com dígito verificador válido.")
        } else if modelo != "55" && modelo != "65" {
            Some("Cancelamento exige uma chave de NF-e modelo 55 ou NFC-e modelo 65.")
        } else if modelo != modelo_df_to_str(config.modelo()) {
            Some("O modelo da chave diverge do modelo configurado.")
        } else if para_int(mid(chave, 0, 2)) != uf {
            Some("A UF da chave diverge da UF configurada.")
        } else if self.cnpj.is_empty() == self.cpf.is_empty() {
            Some("Informe o CNPJ ou o CPF do emitente.")
        } else {
            self.erro_no_autor().or_else(|| {
                self.substituicao()
                    .then(|| self.erro_na_substituta())
                    .flatten()
            })
        };
        if let Some(erro) = erro {
            return Err(erro.into());
        }
        self.id = format!("ID{}{chave}01", tp_evento_to_str(self.tpevento));
        if self.dhevento.is_none() {
            self.dhevento = Some(agora());
        }
        Ok(())
    }

    fn erro_no_autor(&self) -> Option<&'static str> {
        let chave = self.chnfe.as_str();
        let serie = para_int(mid(chave, 22, 3));
        let nff = mid(chave, 34, 1) == "3";
        // Na NFF, o quinto dígito do nNF indica o tipo de documento do emitente.
        let tipo_nff = mid(chave, 29, 1);
        let serie_cpf = (910..=969).contains(&serie);
        let documento = mid(chave, 6, 14);
        if self.cpf.is_empty() {
            let aceita = if nff { tipo_nff == "1" } else { !serie_cpf };
            return (!aceita || self.cnpj != documento)
                .then_some("O CNPJ do autor diverge do emitente da chave.");
        }
        let aceita = if nff {
            tipo_nff == "2"
        } else {
            serie_cpf || (890..=899).contains(&serie)
        };
        if !aceita || zeros_a_esquerda(&self.cpf, 14) != documento {
            Some("O CPF do autor diverge do emitente da chave.")
        } else if !cpf_valido(&self.cpf) {
            Some("Informe um CPF válido para o autor do cancelamento.")
        } else {
            None
        }
    }

    fn erro_na_substituta(&self) -> Option<&'static str> {
        let chave = self.chnfe.as_str();
        let substituta = self.chnferef.as_str();
        let mes = |chave: &str| para_int(mid(chave, 2, 2)) * 12 + para_int(mid(chave, 4, 2));
        if mid(chave, 20, 2) != "65" {
            Some("Cancelamento por substituição é exclusivo da NFC-e modelo 65.")
        } else if mid(chave, 34, 1) != "1" {
            Some("A NFC-e a ser cancelada por substituição deve ter emissão normal.")
        } else if !chave_valida(substituta) {
            Some("Informe a chave substituta com 44 posições e dígito verificador válido.")
        } else if substituta == chave
            || mid(substituta, 0, 2) != mid(chave, 0, 2)
            || mid(substituta, 6, 16) != mid(chave, 6, 16)
            || mid(substituta, 34, 1) == "1"
        {
            Some(
                "Informe uma chave substituta distinta, da mesma UF, emitente e modelo, emitida \
                 em contingência.",
            )
        } else if !(mes(chave) - 1..=mes(chave)).contains(&mes(substituta)) {
            Some(
                "O ano e mês da chave substituta devem ser iguais aos da NFC-e cancelada ou do \
                 mês anterior.",
            )
        } else {
            None
        }
    }

    fn escrever(&self, config: &ConfigNFe, uf: i32) -> String {
        let uf = uf.to_string();
        let mut xml = XmlEscritor::new();
        xml.abrir("evento");
        xml.atributo("xmlns", NAMESPACE_NFE);
        xml.atributo("versao", &self.versao);
        xml.abrir("infEvento");
        xml.atributo("Id", &self.id);
        xml.texto("cOrgao", &uf);
        xml.texto("tpAmb", tp_amb_to_str(config.webservices.tpamb()));
        if !self.cnpj.is_empty() {
            xml.texto("CNPJ", &self.cnpj);
        } else {
            xml.texto("CPF", &self.cpf);
        }
        xml.texto("chNFe", &self.chnfe);
        xml.texto(
            "dhEvento",
            &data_para_str(self.dhevento(), FormatoData::Iso),
        );
        xml.texto("tpEvento", tp_evento_to_str(self.tpevento));
        xml.texto("nSeqEvento", "1");
        xml.texto("verEvento", &self.versao);
        xml.abrir("detEvento");
        xml.atributo("versao", &self.versao);
        if self.substituicao() {
            xml.texto("descEvento", "Cancelamento por substituicao");
            xml.texto("cOrgaoAutor", &uf);
            xml.texto("tpAutor", "1");
            xml.texto("verAplic", &self.veraplic);
        } else {
            xml.texto("descEvento", "Cancelamento");
        }
        xml.texto("nProt", &self.nprot);
        xml.texto("xJust", &self.xjust);
        if self.substituicao() {
            xml.texto("chNFeRef", &self.chnferef);
        }
        xml.concluir()
    }

    fn tratar_retorno(
        &mut self,
        config: &ConfigNFe,
        mut lote: RetEnvEvento,
        resposta: String,
    ) -> Result<(), String> {
        self.retorno.preencher(&lote, resposta);
        // Lote processado não significa que o cancelamento foi homologado.
        if lote.cstat() != 128 {
            return Ok(());
        }
        let total = lote.retevento.count();
        let Some(ret) = lote.retevento.value_mut(0).filter(|_| total == 1) else {
            return Err(
                "O retorno do lote deve conter somente o evento de cancelamento enviado.".into(),
            );
        };
        let inf = &ret.infevento;
        // 135: homologado. 155: homologado fora de prazo.
        if !matches!(inf.cstat(), 135 | 155) {
            return Ok(());
        }
        if inf.chnfe() != self.chnfe
            || inf.tpevento() != self.tpevento
            || inf.nseqevento() != 1
            || inf.tpamb() != config.webservices.tpamb()
        {
            return Err("O retorno de cancelamento não corresponde ao evento enviado.".into());
        }
        let processado = montar_processado(&self.xml_assinado, ret.xml());
        validar(config, &processado, &self.schema("procEvento"))?;
        self.retorno.set_xml(processado.as_str());
        salvar_processado(config, ret, processado, &self.id)
    }
}
