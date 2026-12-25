// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

use regex::Regex;
use roxmltree::Document;

use super::leitura::ler_ret_evento;
use super::t_evento::{fisco_prorrogacao, prorrogacao};
use crate::base::container::Container;
use crate::base::convdf::{ModeloDF, TpAmb, modelo_df_to_str, str_to_tp_amb};
use crate::base::utilitario::{extrair, mid, para_int, zeros_a_esquerda};
use crate::base::xml::XmlLeitor;
use crate::convnf::{
    TpAutorizacao, TpEmis, TpEvento, WebServicesNF, chave_admite_contrib_exclusivo_ibscbs,
    descricao_evento_entrega, descricao_evento_rtc, descricao_manifestacao, evento_rtc_fisco,
    orgao_evento_entrega,
};
use crate::rust_nfe::wsnfe::{Servico, codigo_uf, isolar, validar};
use crate::rust_nfe::xmlwrite::NAMESPACE_NFE;
use crate::rust_nfe::{ConfigNFe, InfEvento, NotaFiscal, RetEnvEvento, RetEvento, TEvento, UrlNFe};

const COND_USO_ATOR: &str = "O emitente ou destinatário da NF-e, declara que permite o \
transportador declarado no campo CNPJ/CPF deste evento a autorizar os transportadores \
subcontratados ou redespachados a terem acesso ao download da NF-e";

/// Envio de eventos em lote. O cancelamento da nota é feito por `CancNFe`.
#[derive(Debug, Clone, Default)]
pub struct EnvEvento {
    pub evento: Container<TEvento>,
    pub retorno: RetEnvEvento,
    versao: String,
    contribuinte_exclusivo_ibscbs: bool,
    erro: String,
}

impl EnvEvento {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Versão do leiaute. Sem informar, é a 1.00.
    pub fn versao(&self) -> &str {
        &self.versao
    }

    pub fn set_versao(&mut self, versao: impl Into<String>) {
        self.versao = versao.into();
    }

    /// Informa que as notas do lote são de contribuinte exclusivo do IBS/CBS, emitidas sem IE
    /// (NT 2026.007, RV 1P10-40). Os eventos do emitente dessas notas vão para a SVRS. Com a nota
    /// carregada em `NotaFiscal`, a biblioteca identifica isso sozinha. Vale até `clear()`.
    pub fn contribuinte_exclusivo_ibscbs(&self) -> bool {
        self.contribuinte_exclusivo_ibscbs
    }

    pub fn set_contribuinte_exclusivo_ibscbs(&mut self, valor: bool) {
        self.contribuinte_exclusivo_ibscbs = valor;
    }

    pub fn erro(&self) -> &str {
        &self.erro
    }

    /// Gera, assina, valida e envia o lote.
    ///
    /// `true` indica que a SEFAZ respondeu. A situação do lote está em `retorno.cstat()` e a de
    /// cada evento, em `retorno.retevento`.
    pub fn enviar_evento(
        &mut self,
        config: &ConfigNFe,
        nota_fiscal: &NotaFiscal,
        id_lote: i32,
    ) -> bool {
        self.erro = self
            .enviar(config, nota_fiscal, id_lote)
            .err()
            .unwrap_or_default();
        self.erro.is_empty()
    }

    fn enviar(
        &mut self,
        config: &ConfigNFe,
        nota_fiscal: &NotaFiscal,
        id_lote: i32,
    ) -> Result<(), String> {
        self.retorno.clear();
        let Some(primeiro) = self.evento.value(0) else {
            return Err("Informe ao menos um evento para enviar.".into());
        };
        let tipo = primeiro.infevento.tpevento();
        let servidor = self.servidor(config, nota_fiscal)?;
        let xml = self.gerar_xml(config, id_lote)?;
        self.validar(config, &xml, tipo)?;
        transmitir(config, tipo, servidor, &xml, &mut self.retorno)?;
        self.tratar_retorno(config, tipo)
    }

    fn versao_1_00(&self) -> bool {
        self.versao.is_empty() || self.versao == "1.00"
    }

    /// O ambiente do evento não foi informado ou é o configurado.
    fn ambiente_confere(&self, config: &ConfigNFe) -> bool {
        self.evento.iter().all(|evento| {
            let ambiente = evento.infevento.tpamb();
            ambiente == TpAmb::None || ambiente == config.webservices.tpamb()
        })
    }

    fn contar(&self, criterio: impl Fn(TpEvento) -> bool) -> usize {
        self.evento
            .iter()
            .filter(|evento| criterio(evento.infevento.tpevento()))
            .count()
    }

    /// O autor é o emitente de uma NF-e sem IE. A série 890-919 (NF-e avulsa) fica de fora.
    fn emitente_exclusivo_ibscbs(&self, nota_fiscal: &NotaFiscal, inf: &InfEvento) -> bool {
        let chave = inf.chnfe().trim();
        if !chave_admite_contrib_exclusivo_ibscbs(chave) {
            return false;
        }
        let emitente = mid(chave, 6, 14);
        let cnpj = inf.cnpj().trim();
        let cpf = inf.cpf().trim();
        let autor_emitente = cnpj.eq_ignore_ascii_case(emitente)
            || (!cpf.is_empty() && zeros_a_esquerda(cpf, 14) == emitente);
        autor_emitente && (self.contribuinte_exclusivo_ibscbs || nota_fiscal.emitente_sem_ie(chave))
    }

    /// Autorizador do lote. Vazio usa o autorizador da UF.
    fn servidor(
        &self,
        config: &ConfigNFe,
        nota_fiscal: &NotaFiscal,
    ) -> Result<&'static str, String> {
        let total = self.evento.count();
        // O lote vai para um único servidor, então os eventos do emitente sem IE (SVRS) não podem
        // ir junto com os demais.
        let exclusivos = self
            .evento
            .iter()
            .filter(|evento| self.emitente_exclusivo_ibscbs(nota_fiscal, &evento.infevento))
            .count();
        if exclusivos > 0 && exclusivos != total {
            return Err(
                "Envie eventos de NF-e de contribuinte exclusivo do IBS/CBS (sem IE do emitente) \
                 em lote separado dos demais eventos."
                    .into(),
            );
        }
        let exclusivo = exclusivos > 0;
        let nfe = config.modelo() == ModeloDF::NFe;
        let inf = &self.evento[0].infevento;
        let primeiro = inf.tpevento();
        if !descricao_evento_rtc(primeiro).is_empty() {
            return Ok(if inf.rtc_ambiente_nacional() {
                "AN" // RV 1355 da NT 2026.011, mesmo com emitente sem IE.
            } else if !inf.usa_autorizador_da_nota() || exclusivo {
                "SVRS"
            } else {
                ""
            });
        }
        match orgao_evento_entrega(primeiro) {
            0 => {}
            91 => return Ok("AN"),
            _ => return Ok("SVRS"),
        }
        if primeiro == TpEvento::EPEC {
            return Ok("AN");
        }
        let manifestacoes = self.contar(|tipo| !descricao_manifestacao(tipo).is_empty());
        if manifestacoes > 0 {
            return if manifestacoes != total {
                Err(
                    "Envie manifestações do destinatário em lote separado dos demais eventos."
                        .into(),
                )
            } else if !nfe || total > 20 || !self.versao_1_00() {
                Err(
                    "Manifestação do destinatário exige modelo 55, versão 1.00 e até 20 eventos \
                     por lote."
                        .into(),
                )
            } else if !self.ambiente_confere(config) {
                Err("O ambiente da manifestação deve ser igual ao ambiente configurado.".into())
            } else {
                Ok("AN")
            };
        }
        let atores = self.contar(|tipo| tipo == TpEvento::AtorInteressadoNFeTransp);
        if atores > 0 {
            return if !nfe {
                Err("Ator interessado é um evento exclusivo da NF-e modelo 55.".into())
            } else if atores != total {
                Err("Envie Ator interessado em lote separado dos demais tipos de evento.".into())
            } else {
                Ok("AN")
            };
        }
        if self.contar(|tipo| matches!(tipo, TpEvento::ECONF | TpEvento::CancelECONF)) > 0 {
            return if self.contar(|tipo| tipo == primeiro) != total {
                Err(
                    "Envie ECONF e cancelamento de ECONF em lotes separados por tipo de evento."
                        .into(),
                )
            } else {
                Ok(if nfe { "SVRS" } else { "" })
            };
        }
        Ok(if exclusivo { "SVRS" } else { "" })
    }

    /// Regras de composição do lote, que variam com o tipo dos eventos.
    fn conferir_lote(&self, config: &ConfigNFe, id_lote: i32) -> Result<(), String> {
        let total = self.evento.count();
        let nfe = config.modelo() == ModeloDF::NFe;
        let lote_valido = nfe && id_lote >= 0 && total <= 20 && self.versao_1_00();
        for evento in &self.evento {
            let tipo = evento.infevento.tpevento();
            if matches!(
                tipo,
                TpEvento::Cancelamento | TpEvento::CancelamentoSubstituicao
            ) {
                return Err(
                    "Eventos 110111 e 110112 devem ser enviados por eventos.canc_nfe.".into(),
                );
            }
            if fisco_prorrogacao(tipo) {
                return Err(
                    "Eventos 411500 a 411503 são exclusivos do Fisco e não podem ser enviados \
                     pelo contribuinte."
                        .into(),
                );
            }
            if evento_rtc_fisco(tipo) {
                return Err(format!(
                    "O evento {} é gerado pelo Fisco e não pode ser enviado pelo contribuinte.",
                    tipo as i32
                ));
            }
        }

        let entregas = self.contar(|tipo| orgao_evento_entrega(tipo) != 0);
        if entregas > 0 {
            let comprovantes = self.contar(|tipo| orgao_evento_entrega(tipo) == 91);
            if comprovantes > 0 && comprovantes != entregas {
                return Err(
                    "Comprovante e insucesso na entrega usam autorizadores distintos.".into(),
                );
            }
            if entregas != total || !lote_valido {
                return Err(
                    "Eventos de entrega exigem lote separado, modelo 55, versão 1.00, idLote não \
                     negativo e até 20 eventos."
                        .into(),
                );
            }
            if !self.ambiente_confere(config) {
                return Err(
                    "O ambiente do evento de entrega deve ser igual ao ambiente configurado."
                        .into(),
                );
            }
        }
        if self.contar(|tipo| !descricao_evento_rtc(tipo).is_empty()) > 0 {
            if total != 1 || id_lote < 0 || !self.versao_1_00() {
                return Err(
                    "Eventos da RTC exigem envio individual, versão 1.00 e idLote não negativo."
                        .into(),
                );
            }
            let inf = &self.evento[0].infevento;
            let modelo = mid(inf.chnfe(), 20, 2);
            if modelo != modelo_df_to_str(config.modelo())
                || (modelo != "55" && !inf.rtc_aceita_nfce())
            {
                return Err(
                    "A chave e o modelo configurado devem corresponder ao modelo aceito pelo \
                     evento."
                        .into(),
                );
            }
            if !self.ambiente_confere(config) {
                return Err("O ambiente do evento deve ser igual ao ambiente configurado.".into());
            }
            if inf.usa_autorizador_da_nota()
                && para_int(mid(inf.chnfe(), 0, 2)) != codigo_uf(config)?
            {
                return Err(
                    "Configure a UF da nota para a vinculação de pagamento ou seu cancelamento."
                        .into(),
                );
            }
        }
        let epec = self.contar(|tipo| tipo == TpEvento::EPEC);
        if epec > 0 {
            if epec != total || !lote_valido {
                return Err(
                    "EPEC exige lote separado, modelo 55, versão 1.00, idLote não negativo e até \
                     20 eventos."
                        .into(),
                );
            }
            if !self.ambiente_confere(config) {
                return Err("O ambiente do EPEC deve ser igual ao ambiente configurado.".into());
            }
            let mut chaves = HashSet::new();
            if !self
                .evento
                .iter()
                .all(|evento| chaves.insert(evento.infevento.chnfe()))
            {
                return Err("O lote aceita um EPEC por chave de acesso.".into());
            }
        }
        let prorrogacoes = self.contar(prorrogacao);
        if prorrogacoes > 0 {
            if !lote_valido {
                return Err(
                    "Prorrogação exige modelo 55, versão 1.00, idLote não negativo e até 20 \
                     eventos por lote."
                        .into(),
                );
            }
            let uf = codigo_uf(config)?;
            if prorrogacoes != total
                || !self.ambiente_confere(config)
                || !self
                    .evento
                    .iter()
                    .all(|evento| para_int(mid(evento.infevento.chnfe(), 0, 2)) == uf)
            {
                return Err(
                    "Envie prorrogação em lote separado, com UF e ambiente iguais aos \
                     configurados."
                        .into(),
                );
            }
        }
        Ok(())
    }

    fn gerar_xml(&mut self, config: &ConfigNFe, id_lote: i32) -> Result<String, String> {
        self.conferir_lote(config, id_lote)?;
        if !config.certificado.carregado() {
            return Err("Carregue o certificado digital antes de enviar eventos.".into());
        }
        if self.versao.is_empty() {
            self.versao = "1.00".into();
        }
        let uf = codigo_uf(config)?;
        let mut eventos = String::new();
        let mut erros = Vec::new();
        for (posicao, evento) in (&mut self.evento).into_iter().enumerate() {
            completar(config, uf, &self.versao, evento);
            if evento.gerar_xml() && evento.assinar_xml(config) {
                eventos.push_str(&extrair(evento.xml_assinado(), "<evento", "</evento>"));
            } else {
                erros.push(format!("Evento {}: {}", posicao + 1, evento.erro()));
            }
        }
        if !erros.is_empty() {
            return Err(erros.join("\n"));
        }
        Ok(montar_lote(&self.versao, id_lote, &eventos))
    }

    fn validar(&mut self, config: &ConfigNFe, xml: &str, tipo: TpEvento) -> Result<(), String> {
        let schema = match tipo {
            TpEvento::ECONF => "envEventoEConf",
            TpEvento::CancelECONF => "envEventoCancEConf",
            TpEvento::AtorInteressadoNFeTransp => "envEventoAtorInteressado",
            _ => "envEvento",
        };
        validar(config, xml, &format!("{schema}_v{}.xsd", self.versao))?;
        for evento in &mut self.evento {
            let tipo = evento.infevento.tpevento();
            let valido = if !descricao_evento_rtc(tipo).is_empty() {
                evento.validar_detalhe_rtc(config)
            } else if prorrogacao(tipo) {
                evento.validar_prorrogacao(config)
            } else {
                true
            };
            if !valido {
                return Err(evento.erro().to_string());
            }
        }
        Ok(())
    }

    /// Reúne cada evento registrado com o respectivo retorno.
    fn tratar_retorno(&mut self, config: &ConfigNFe, tipo: TpEvento) -> Result<(), String> {
        let rtc = !descricao_evento_rtc(tipo).is_empty();
        let entrega = orgao_evento_entrega(tipo) != 0;
        // 128: lote processado.
        if (rtc || entrega || prorrogacao(tipo)) && self.retorno.cstat() != 128 {
            return Ok(());
        }
        if entrega {
            self.conferir_entrega(config)?;
        }
        if rtc && self.retorno.retevento.count() != 1 {
            return Err("O lote processado da RTC deve retornar exatamente um evento.".into());
        }

        for ret in &mut self.retorno.retevento {
            // 135: evento registrado e vinculado à nota. 136: registrado, sem o vínculo. O EPEC
            // aceito retorna 136 porque a NF-e ainda não existe (MOC 7.0, 5.12.4).
            let inf = &ret.infevento;
            let aceita_136 = rtc
                || entrega
                || matches!(tipo, TpEvento::EPEC | TpEvento::AtorInteressadoNFeTransp)
                || !descricao_manifestacao(tipo).is_empty();
            if inf.cstat() != 135 && !(inf.cstat() == 136 && aceita_136) {
                continue;
            }
            let enviado = (&mut self.evento).into_iter().find(|evento| {
                let enviado = &evento.infevento;
                inf.chnfe() == enviado.chnfe()
                    && inf.tpevento() == enviado.tpevento()
                    && inf.nseqevento() == enviado.nseqevento()
            });
            let Some(enviado) = enviado else {
                if rtc {
                    return Err("O retorno da RTC não corresponde ao evento enviado.".into());
                }
                if prorrogacao(tipo) {
                    return Err(
                        "O retorno de prorrogação não corresponde ao evento enviado.".into(),
                    );
                }
                continue;
            };
            let mesmo_ambiente = inf.tpamb() == enviado.infevento.tpamb();
            if rtc && (!mesmo_ambiente || inf.nprot().is_empty()) {
                return Err("Retorno de evento com ambiente divergente ou sem protocolo.".into());
            }
            if prorrogacao(tipo) && !mesmo_ambiente {
                return Err("O retorno de prorrogação não corresponde ao evento enviado.".into());
            }
            let processado = montar_processado(enviado.xml_assinado(), ret.xml());
            if prorrogacao(tipo) {
                validar(config, &processado, "procEventoNFe_v1.00.xsd")?;
            }
            // O nome do arquivo usa o Id enviado, já que o retornado é o do protocolo.
            salvar_processado(config, ret, processado, enviado.infevento.id())?;
        }
        Ok(())
    }

    fn conferir_entrega(&self, config: &ConfigNFe) -> Result<(), String> {
        if self.retorno.retevento.count() != self.evento.count() {
            return Err(
                "A quantidade de retornos do lote de entrega diverge da quantidade enviada.".into(),
            );
        }
        let mut enviados: HashSet<String> = self
            .evento
            .iter()
            .map(|evento| evento.infevento.id().to_string())
            .collect();
        for ret in &self.retorno.retevento {
            let inf = &ret.infevento;
            if !matches!(inf.cstat(), 135 | 136) {
                continue;
            }
            let id = compor_id(inf.tpevento(), inf.chnfe(), inf.nseqevento());
            if !enviados.remove(&id)
                || inf.tpamb() != config.webservices.tpamb()
                || inf.nprot().is_empty()
            {
                return Err(
                    "A confirmação de entrega está duplicada ou diverge do evento enviado, \
                     ambiente ou protocolo."
                        .into(),
                );
            }
        }
        Ok(())
    }
}

fn compor_id(tipo: TpEvento, chave: &str, sequencia: i32) -> String {
    let mut inf = InfEvento::default();
    inf.set_tpevento(tipo);
    inf.set_chnfe(chave);
    inf.set_nseqevento(sequencia);
    inf.compor_id()
}

/// Preenche os campos do evento que decorrem do tipo e da configuração.
fn completar(config: &ConfigNFe, uf: i32, versao: &str, evento: &mut TEvento) {
    evento.set_versao(versao);
    let inf = &mut evento.infevento;
    let tipo = inf.tpevento();
    if inf.tpamb() == TpAmb::None {
        inf.set_tpamb(config.webservices.tpamb());
    }
    let mut fixar = |orgao: i32, descricao: &str| {
        inf.set_corgao(orgao);
        inf.set_verevento("1.00");
        if !descricao.is_empty() {
            inf.detevento.set_descevento(descricao);
        }
    };
    match tipo {
        TpEvento::CartaCorrecao => {
            if inf.corgao() == 0 {
                inf.set_corgao(uf);
            }
            if inf.detevento.descevento().is_empty() {
                inf.detevento.set_descevento("Carta de Correcao");
            }
        }
        TpEvento::EPEC => {
            fixar(91, "EPEC");
            if inf.nseqevento() == 0 {
                inf.set_nseqevento(1);
            }
        }
        TpEvento::PedidoProrrogacao1 | TpEvento::PedidoProrrogacao2 => {
            fixar(uf, "Pedido de Prorrogacao");
        }
        TpEvento::CancelPedidoProrrogacao1 | TpEvento::CancelPedidoProrrogacao2 => {
            fixar(uf, "Cancelamento de Pedido de Prorrogacao");
        }
        TpEvento::AtorInteressadoNFeTransp => {
            fixar(91, "Ator interessado na NF-e");
            let det = &mut inf.detevento;
            if det.tpautorizacao() == TpAutorizacao::PermiteTranspAutTransp
                && det.xconduso().is_empty()
            {
                det.set_xconduso(COND_USO_ATOR);
            }
        }
        TpEvento::ECONF => fixar(orgao_econf(config, uf), "ECONF"),
        TpEvento::CancelECONF => {
            fixar(
                orgao_econf(config, uf),
                "Cancelamento Conciliação Financeira",
            );
        }
        _ if orgao_evento_entrega(tipo) != 0 => {
            fixar(orgao_evento_entrega(tipo), descricao_evento_entrega(tipo));
            let autor = para_int(mid(inf.chnfe(), 0, 2));
            inf.detevento.set_corgaoautor(autor);
        }
        _ if !descricao_manifestacao(tipo).is_empty() => fixar(91, ""),
        _ if !descricao_evento_rtc(tipo).is_empty() => {
            let orgao = if inf.corgao() != 0 {
                inf.corgao()
            } else if inf.usa_autorizador_da_nota() || tipo == TpEvento::CancelamentoEvento {
                // No cancelamento, a NT informa a UF no envelope, inclusive no envio à SVRS.
                uf
            } else if inf.rtc_ambiente_nacional() {
                91
            } else {
                92
            };
            let descricao = inf.descricao_rtc();
            inf.set_corgao(orgao);
            inf.set_verevento("1.00");
            inf.detevento.set_descevento(descricao);
            if inf.detevento.corgaoautor() == 0 {
                inf.detevento.set_corgaoautor(uf);
            }
        }
        _ => {}
    }
    let id = inf.compor_id();
    inf.set_id(id);
}

/// Na NFC-e, o ECONF é da SVRS só quando ela é a autorizadora da UF.
fn orgao_econf(config: &ConfigNFe, uf: i32) -> i32 {
    if config.modelo() == ModeloDF::NFe {
        return 92;
    }
    let url = |servidor| {
        UrlNFe::url_servidor(
            config.webservices.uf(),
            config.webservices.tpamb(),
            TpEmis::Normal,
            ModeloDF::NFCe,
            config.versao(),
            WebServicesNF::NFeRecepcaoEvento,
            servidor,
        )
    };
    let svrs = url("SVRS");
    if !svrs.is_empty() && url("") == svrs {
        92
    } else {
        uf
    }
}

pub(super) fn montar_lote(versao: &str, id_lote: i32, eventos: &str) -> String {
    format!(
        "<envEvento xmlns=\"{NAMESPACE_NFE}\" versao=\"{versao}\"><idLote>{id_lote:015}</idLote>\
         {eventos}</envEvento>"
    )
}

pub(super) fn montar_processado(evento_assinado: &str, ret_evento: &str) -> String {
    format!(
        "<procEventoNFe xmlns=\"{NAMESPACE_NFE}\" versao=\"1.00\">{}{ret_evento}</procEventoNFe>",
        extrair(evento_assinado, "<evento", "</evento>")
    )
}

/// Guarda o evento processado no retorno e o grava, quando configurado.
pub(super) fn salvar_processado(
    config: &ConfigNFe,
    ret: &mut RetEvento,
    processado: String,
    id: &str,
) -> Result<(), String> {
    ret.set_xml(processado);
    if config.arquivos.salvar() {
        let nome = format!("{}-procEventoNFe", id.trim_start_matches("ID"));
        ret.salvar_xml(config.caminho_evento(), &nome)
            .map_err(|erro| {
                format!("O evento foi registrado, mas houve erro ao salvar o XML: {erro}")
            })?;
    }
    Ok(())
}

/// Envia o lote e lê o retorno. Devolve o `retEnvEvento` recebido.
pub(super) fn transmitir(
    config: &ConfigNFe,
    tipo: TpEvento,
    servidor: &str,
    xml: &str,
    retorno: &mut RetEnvEvento,
) -> Result<String, String> {
    let resposta = Servico::no_servidor(config, WebServicesNF::NFeRecepcaoEvento, servidor)
        .enviar(xml, "retEnvEvento")?;
    ler_retorno(config, tipo, &resposta, retorno)?;
    Ok(resposta)
}

fn ler_retorno(
    config: &ConfigNFe,
    tipo: TpEvento,
    resposta: &str,
    retorno: &mut RetEnvEvento,
) -> Result<(), String> {
    // Na rejeição 142, o retorno do EPEC traz até 50 chNFePend, que o retEnvEvento não prevê. O
    // schema oficial do EPEC não compila; por isso as chaves saem só da cópia validada. Chave fora
    // do formato permanece e é recusada pelo schema.
    static CHAVE_PENDENTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"<chNFePend>[0-9]{6}[0-9A-Z]{12}[0-9]{26}</chNFePend>\s*").unwrap()
    });
    let schema = match tipo {
        TpEvento::ECONF => "retEventoEConf",
        TpEvento::CancelECONF => "retEventoCancEConf",
        TpEvento::AtorInteressadoNFeTransp => "retEnvEventoAtorInteressado",
        TpEvento::Cancelamento => "retEnvEventoCancNFe",
        TpEvento::CancelamentoSubstituicao => "retEnvEventoCancSubst",
        _ => "retEnvEvento",
    };
    let copia = if tipo == TpEvento::EPEC {
        CHAVE_PENDENTE.replace_all(resposta, "")
    } else {
        resposta.into()
    };
    validar(config, &copia, &format!("{schema}_v1.00.xsd"))
        .map_err(|erro| format!("O retorno do webservice não é válido. {erro}"))?;

    let documento = Document::parse(resposta).map_err(|erro| format!("XML inválido: {erro}"))?;
    let raiz = documento.root_element();
    retorno.set_versao(raiz.attribute("versao").unwrap_or_default());
    let campos: HashMap<&str, &str> = raiz
        .children()
        .filter_map(|no| Some((no.tag_name().name(), no.text()?.trim())))
        .collect();
    let campo = |nome: &str| campos.get(nome).copied().unwrap_or_default();
    retorno.set_idlote(para_int(campo("idLote")));
    retorno.set_tpamb(str_to_tp_amb(campo("tpAmb")));
    retorno.set_veraplic(campo("verAplic"));
    retorno.set_corgao(para_int(campo("cOrgao")));
    retorno.set_cstat(para_int(campo("cStat")));
    retorno.set_xmotivo(campo("xMotivo"));
    for no in raiz
        .children()
        .filter(|no| no.tag_name().name() == "retEvento")
    {
        // O texto é preservado, porque o Fisco pode ter assinado o retorno.
        let xml = isolar(no, resposta);
        let mut ret = RetEvento::default();
        ler_ret_evento(&mut XmlLeitor::new(&xml)?, &mut ret);
        ret.set_xml(xml);
        retorno.retevento.add_item(ret);
    }
    Ok(())
}
