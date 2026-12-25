// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;

use roxmltree::Document;

use super::leitura::ler_evento;
use crate::base::assinatura::assinar_xml;
use crate::base::container::Container;
use crate::base::convdf::{UF, int_to_uf, tp_amb_to_str, uf_to_str};
use crate::base::utilitario::{
    FormatoData, chave_valida, cpf_valido, data_para_str, decimal, formato_de_chave, instante, mid,
    para_int, right, zeros_a_esquerda,
};
use crate::base::xml::{XmlEscritor, XmlLeitor};
use crate::convnf::{
    IndPag, TBand, TpAutor, TpAutorizacao, TpEvento, TpMotivo, TpNF, c_motivo_estorno_to_str,
    descricao_evento_entrega, descricao_evento_rtc, descricao_manifestacao, evento_rtc_fisco,
    evento_somente_leitura, ind_pag_to_str, orgao_evento_entrega, t_band_to_str, t_pag_to_str,
    tp_autor_to_str, tp_autorizacao_to_str, tp_evento_to_str, tp_motivo_to_str, tp_nf_to_str,
};
use crate::rust_nfe::wsnfe::{isolar, validar};
use crate::rust_nfe::xmlwrite::NAMESPACE_NFE;
use crate::rust_nfe::{
    ConfigNFe, CreditoPresumidoEvento, DetEvento, DetEventoRTC, DetPag, GPercParticipacao,
    GPerecimento, InfEvento,
};

/// Evento de uma nota.
#[derive(Debug, Clone, Default)]
pub struct TEvento {
    pub infevento: InfEvento,
    versao: String,
    xml_original: String,
    xml_assinado: String,
    erro: String,
}

fn pedido_prorrogacao(tipo: TpEvento) -> bool {
    matches!(
        tipo,
        TpEvento::PedidoProrrogacao1 | TpEvento::PedidoProrrogacao2
    )
}

fn cancel_prorrogacao(tipo: TpEvento) -> bool {
    matches!(
        tipo,
        TpEvento::CancelPedidoProrrogacao1 | TpEvento::CancelPedidoProrrogacao2
    )
}

pub(super) fn prorrogacao(tipo: TpEvento) -> bool {
    pedido_prorrogacao(tipo) || cancel_prorrogacao(tipo)
}

pub(super) fn fisco_prorrogacao(tipo: TpEvento) -> bool {
    matches!(
        tipo,
        TpEvento::FiscoPedidoProrrogacao1
            | TpEvento::FiscoPedidoProrrogacao2
            | TpEvento::FiscoCancelPedidoProrrogacao1
            | TpEvento::FiscoCancelPedidoProrrogacao2
    )
}

impl TEvento {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn versao(&self) -> &str {
        &self.versao
    }

    pub fn set_versao(&mut self, versao: impl Into<String>) {
        self.versao = versao.into();
    }

    pub fn xml_original(&self) -> &str {
        &self.xml_original
    }

    pub fn set_xml_original(&mut self, xml: impl Into<String>) {
        self.xml_original = xml.into();
    }

    pub fn xml_assinado(&self) -> &str {
        &self.xml_assinado
    }

    pub fn set_xml_assinado(&mut self, xml: impl Into<String>) {
        self.xml_assinado = xml.into();
    }

    pub fn erro(&self) -> &str {
        &self.erro
    }

    fn concluir(&mut self, resultado: Result<(), String>) -> bool {
        self.erro = resultado.err().unwrap_or_default();
        self.erro.is_empty()
    }

    /// Assina o XML gerado. Em caso de falha, o motivo fica em [`Self::erro`].
    pub fn assinar_xml(&mut self, config: &ConfigNFe) -> bool {
        let resultado = self.assinar(config);
        self.concluir(resultado)
    }

    fn assinar(&mut self, config: &ConfigNFe) -> Result<(), String> {
        let tipo = self.infevento.tpevento();
        let epec = tipo == TpEvento::EPEC;
        if epec || !descricao_manifestacao(tipo).is_empty() || orgao_evento_entrega(tipo) != 0 {
            let sufixo = if epec { "NFe" } else { "" };
            validar_detalhe(config, &self.xml_original, tipo, sufixo)?;
        }
        self.xml_assinado = assinar_xml(
            &self.xml_original,
            "infEvento",
            self.infevento.id(),
            &config.certificado,
        )?;
        Ok(())
    }

    /// Gera o XML do evento. Em caso de falha, o motivo fica em [`Self::erro`].
    pub fn gerar_xml(&mut self) -> bool {
        self.xml_original.clear();
        self.xml_assinado.clear();
        let resultado = self
            .validar_dados()
            .map(|()| self.xml_original = self.escrever());
        self.concluir(resultado)
    }

    fn validar_dados(&self) -> Result<(), String> {
        let tipo = self.infevento.tpevento();
        let codigo = tp_evento_to_str(tipo);
        if tipo == TpEvento::None {
            return Err("Informe o tipo do evento.".into());
        }
        if fisco_prorrogacao(tipo) {
            return Err(
                "Eventos 411500 a 411503 são exclusivos do Fisco; use ler_xml_prorrogacao para \
                 importar a resposta."
                    .into(),
            );
        }
        if evento_rtc_fisco(tipo) {
            return Err(format!(
                "O evento {codigo} é gerado exclusivamente pelo Fisco."
            ));
        }
        if evento_somente_leitura(tipo) {
            return Err(format!(
                "O evento {codigo} é gerado pelo Fisco ou propagado pelo Ambiente Nacional; a \
                 biblioteca só o identifica na leitura."
            ));
        }
        let erro = if prorrogacao(tipo) {
            self.validar_dados_prorrogacao()
        } else if !descricao_manifestacao(tipo).is_empty() {
            validar_dados_manifestacao(&self.infevento)
        } else if !descricao_evento_rtc(tipo).is_empty() {
            return validar_dados_rtc(&self.infevento);
        } else if orgao_evento_entrega(tipo) != 0 {
            validar_dados_entrega(&self.infevento)
        } else if tipo == TpEvento::EPEC {
            validar_dados_epec(&self.infevento)
        } else if tipo == TpEvento::AtorInteressadoNFeTransp {
            validar_dados_ator(&self.infevento)
        } else {
            None
        };
        erro.map_or(Ok(()), |erro| Err(erro.into()))
    }

    fn escrever(&self) -> String {
        let inf = &self.infevento;
        let tipo = inf.tpevento();
        let ver_evento = if inf.verevento().is_empty() {
            &self.versao
        } else {
            inf.verevento()
        };
        let mut xml = XmlEscritor::new();
        xml.abrir("evento");
        xml.atributo("xmlns", NAMESPACE_NFE);
        xml.atributo("versao", &self.versao);
        xml.abrir("infEvento");
        xml.atributo("Id", inf.id());
        xml.texto("cOrgao", &inf.corgao().to_string());
        xml.texto("tpAmb", tp_amb_to_str(inf.tpamb()));
        opcional(&mut xml, "CNPJ", inf.cnpj());
        opcional(&mut xml, "CPF", inf.cpf());
        xml.texto("chNFe", inf.chnfe());
        xml.texto("dhEvento", &iso(inf.dhevento()));
        xml.texto("tpEvento", tp_evento_to_str(tipo));
        xml.texto("nSeqEvento", &inf.nseqevento().to_string());
        xml.texto("verEvento", ver_evento);
        xml.abrir("detEvento");
        xml.atributo("versao", ver_evento);

        // O texto de `descEvento` é fixo nos eventos que têm uma única redação aceita.
        let descricao = [
            descricao_manifestacao(tipo),
            inf.descricao_rtc(),
            descricao_evento_entrega(tipo),
        ]
        .into_iter()
        .find(|texto| !texto.is_empty())
        .unwrap_or(inf.detevento.descevento());
        xml.texto("descEvento", descricao);
        escrever_detalhe(&mut xml, inf);
        xml.concluir()
    }

    fn validar_dados_prorrogacao(&self) -> Option<&'static str> {
        let inf = &self.infevento;
        let det = &inf.detevento;
        let chave = inf.chnfe();
        if !formato_de_chave(chave) || mid(chave, 20, 2) != "55" {
            Some("Prorrogação exige uma chave de acesso de NF-e modelo 55 com 44 posições.")
        } else if self.versao != "1.00" || inf.verevento() != "1.00" {
            Some("Prorrogação exige a versão 1.00 do evento e do detalhe.")
        } else if inf.corgao() != para_int(mid(chave, 0, 2)) {
            Some("O órgão do evento de prorrogação deve ser a UF da chave da NF-e.")
        } else if !(1..=99).contains(&inf.nseqevento()) {
            Some("Prorrogação exige nSeqEvento de 1 a 99, controlado pela aplicação.")
        } else if cancel_prorrogacao(inf.tpevento()) {
            let pedido = if inf.tpevento() == TpEvento::CancelPedidoProrrogacao1 {
                TpEvento::PedidoProrrogacao1
            } else {
                TpEvento::PedidoProrrogacao2
            };
            if !id_de_evento(det.idpedidocancelado(), pedido, chave) {
                Some("idPedidoCancelado deve identificar um pedido do mesmo prazo e da mesma NF-e.")
            } else if !det.itempedido.is_empty() {
                Some(
                    "Cancelamento de pedido não permite itemPedido; informe idPedidoCancelado e \
                     o protocolo do pedido.",
                )
            } else {
                None
            }
        } else if !det.idpedidocancelado().is_empty() {
            Some("idPedidoCancelado é exclusivo do cancelamento de pedido de prorrogação.")
        } else if !(1..=990).contains(&det.itempedido.count()) {
            Some("Pedido de prorrogação exige de 1 a 990 itens.")
        } else if !numeros_unicos(det.itempedido.iter().map(|item| item.numitem()), 990) {
            Some("Número de item de prorrogação deve ser único e estar entre 1 e 990.")
        } else if !det
            .itempedido
            .iter()
            .all(|item| (0.0..100_000_000_000.0).contains(&item.qtdeitem()))
        {
            Some("Quantidade do item de prorrogação inválida.")
        } else {
            None
        }
    }

    fn xml_atual(&self) -> &str {
        if self.xml_assinado.is_empty() {
            &self.xml_original
        } else {
            &self.xml_assinado
        }
    }

    /// Valida o detalhe de um evento da RTC pelo schema próprio dele.
    pub fn validar_detalhe_rtc(&mut self, config: &ConfigNFe) -> bool {
        let tipo = self.infevento.tpevento();
        let resultado = if descricao_evento_rtc(tipo).is_empty() {
            Err("Informe um evento da RTC.".into())
        } else {
            validar_detalhe(config, self.xml_atual(), tipo, "")
        };
        self.concluir(resultado)
    }

    /// Valida o envelope e o detalhe de um evento de prorrogação (NT 2015.001).
    pub fn validar_prorrogacao(&mut self, config: &ConfigNFe) -> bool {
        let resultado = self.conferir_prorrogacao(config);
        self.concluir(resultado)
    }

    fn conferir_prorrogacao(&self, config: &ConfigNFe) -> Result<(), String> {
        let inf = &self.infevento;
        let tipo = inf.tpevento();
        if !prorrogacao(tipo) && !fisco_prorrogacao(tipo) {
            return Err("Informe um evento da NT 2015.001.".into());
        }
        if prorrogacao(tipo)
            && let Some(erro) = self.validar_dados_prorrogacao()
        {
            return Err(erro.into());
        }
        let xml = self.xml_atual();
        let documento = Document::parse(xml).map_err(|erro| format!("XML inválido: {erro}"))?;
        match documento.root_element().tag_name().name() {
            "evento" => validar(
                config,
                &format!(
                    "<envEvento xmlns=\"{NAMESPACE_NFE}\" versao=\"1.00\"><idLote>0</idLote>{}\
                     </envEvento>",
                    isolar(documento.root_element(), xml)
                ),
                "envEvento_v1.00.xsd",
            )?,
            "procEventoNFe" => validar(config, xml, "procEventoNFe_v1.00.xsd")?,
            _ => return Err("Informe um XML evento ou procEventoNFe.".into()),
        }
        validar_detalhe(config, xml, tipo, "")?;
        if self.versao != "1.00"
            || inf.verevento() != "1.00"
            || mid(inf.chnfe(), 20, 2) != "55"
            || !(1..=99).contains(&inf.nseqevento())
            || inf.id() != inf.compor_id()
        {
            return Err(
                "Evento de prorrogação exige modelo 55, sequência de 1 a 99 e Id correspondente \
                 ao tipo, chave e sequência."
                    .into(),
            );
        }
        if fisco_prorrogacao(tipo) {
            // O código do pedido é o da resposta menos 300000.
            let pedido = inf.detevento.idpedido();
            let prefixo = format!("ID{}{}", tipo as i32 - 300_000, inf.chnfe());
            if !pedido.starts_with(&prefixo) || right(pedido, 2) == "00" {
                return Err(
                    "idPedido da resposta do Fisco deve corresponder ao tipo e à NF-e do pedido \
                     original."
                        .into(),
                );
            }
            let itens = &inf.detevento.resppedido.itempedido;
            if !numeros_unicos(itens.iter().map(|item| item.numitem()), 990) {
                return Err("Resposta do Fisco exige número de item único de 1 a 990.".into());
            }
        }
        Ok(())
    }

    /// Importa um `evento` ou `procEventoNFe` da NT 2015.001 e o valida pelos schemas.
    ///
    /// Não consulta a distribuição de DF-e nem verifica a assinatura digital do XML importado.
    pub fn ler_xml_prorrogacao(&mut self, xml: &str, config: &ConfigNFe) -> bool {
        self.clear();
        let resultado = self
            .importar(xml)
            .and_then(|()| self.conferir_prorrogacao(config));
        if resultado.is_err() {
            self.clear();
        }
        self.concluir(resultado)
    }

    fn importar(&mut self, texto: &str) -> Result<(), String> {
        let xml = &mut XmlLeitor::new(texto)?;
        let mut encontrou = false;
        while !xml.acabou() {
            if xml.inicio() && xml.nome() == "evento" {
                if encontrou {
                    return Err("Informe somente um evento ou procEventoNFe por importação.".into());
                }
                encontrou = true;
                ler_evento(xml, self);
            }
            xml.avancar();
        }
        if !encontrou {
            return Err("XML sem evento de prorrogação.".into());
        }
        // Preserva integralmente o documento recebido, inclusive a assinatura.
        self.xml_original = texto.to_string();
        Ok(())
    }
}

/// Valida o `detEvento` pelo schema do tipo de evento, que não faz parte do schema do lote.
fn validar_detalhe(
    config: &ConfigNFe,
    xml: &str,
    tipo: TpEvento,
    sufixo: &str,
) -> Result<(), String> {
    let documento = Document::parse(xml).map_err(|erro| format!("XML inválido: {erro}"))?;
    let detalhe = documento
        .descendants()
        .find(|no| no.has_tag_name((NAMESPACE_NFE, "detEvento")))
        .ok_or("O evento não contém detEvento.")?;
    let schema = format!("e{}{sufixo}_v1.00.xsd", tp_evento_to_str(tipo));
    validar(config, &isolar(detalhe, xml), &schema)
}

/// `ID`, tipo, chave e sequência diferente de zero, com dois dígitos.
fn id_de_evento(id: &str, tipo: TpEvento, chave: &str) -> bool {
    id.strip_prefix("ID")
        .and_then(|id| id.strip_prefix(tp_evento_to_str(tipo)))
        .and_then(|id| id.strip_prefix(chave))
        .is_some_and(|sequencia| {
            sequencia.len() == 2
                && sequencia.bytes().all(|byte| byte.is_ascii_digit())
                && sequencia != "00"
        })
}

fn numeros_unicos(numeros: impl Iterator<Item = i32>, maximo: i32) -> bool {
    let mut vistos = HashSet::new();
    numeros
        .into_iter()
        .all(|numero| (1..=maximo).contains(&numero) && vistos.insert(numero))
}

fn validar_dados_epec(inf: &InfEvento) -> Option<&'static str> {
    let det = &inf.detevento;
    let dest = &det.dest;
    let chave = inf.chnfe();
    let documentos = [dest.cnpj(), dest.cpf(), dest.idestrangeiro()]
        .iter()
        .filter(|documento| !documento.is_empty())
        .count();
    if !formato_de_chave(chave) || mid(chave, 20, 2) != "55" || mid(chave, 34, 1) != "4" {
        Some("EPEC exige uma chave de acesso de NF-e modelo 55 com tpEmis=4.")
    } else if inf.nseqevento() != 1 {
        Some("EPEC exige nSeqEvento=1.")
    } else if inf.cnpj().is_empty() == inf.cpf().is_empty() {
        Some("Informe o CNPJ ou o CPF do emitente no EPEC.")
    } else if instante(inf.dhevento()).is_none()
        || instante(det.dhemi()).is_none()
        || det.veraplic().trim().is_empty()
        || det.veraplic().chars().count() > 20
        || !matches!(det.tpnf(), TpNF::Entrada | TpNF::Saida)
        || det.ie().trim().is_empty()
    {
        Some("EPEC exige dhEvento, dhEmi, verAplic, tpNF e IE do emitente.")
    } else if uf_do_destinatario(dest.uf()).len() != 2 {
        Some("Informe o código IBGE da UF do destinatário do EPEC ou 99 para o exterior.")
    } else if (dest.uf() == 99 && (!dest.cnpj().is_empty() || !dest.cpf().is_empty()))
        || (dest.uf() != 99 && documentos != 1)
    {
        Some("Informe um único documento do destinatário do EPEC. Para UF EX, use idEstrangeiro.")
    } else {
        None
    }
}

/// Sigla da UF; `EX` para o exterior, de código 99.
fn uf_do_destinatario(codigo: i32) -> &'static str {
    if codigo == 99 {
        "EX"
    } else {
        uf_to_str(int_to_uf(codigo))
    }
}

fn validar_dados_ator(inf: &InfEvento) -> Option<&'static str> {
    let det = &inf.detevento;
    let transportador = det.tpautor() == TpAutor::EmpresaTerceiros;
    if mid(inf.chnfe(), 20, 2) != "55" {
        Some("Ator interessado exige uma chave de NF-e modelo 55.")
    } else if !transportador
        && !matches!(
            det.tpautor(),
            TpAutor::EmpresaEmitente | TpAutor::EmpresaDestinataria
        )
    {
        Some("Ator interessado exige tpAutor 1, 2 ou 3.")
    } else if transportador && det.tpautorizacao() != TpAutorizacao::None {
        Some("Transportador contratado não pode informar tpAutorizacao.")
    } else if !transportador
        && !matches!(
            det.tpautorizacao(),
            TpAutorizacao::NaoPermite | TpAutorizacao::PermiteTranspAutTransp
        )
    {
        Some("Emitente e destinatário devem informar tpAutorizacao 0 ou 1.")
    } else if det.tpautorizacao() != TpAutorizacao::PermiteTranspAutTransp
        && !det.xconduso().is_empty()
    {
        Some("xCondUso só pode ser informado com tpAutorizacao 1.")
    } else {
        None
    }
}

fn validar_dados_entrega(inf: &InfEvento) -> Option<&'static str> {
    let det = &inf.detevento;
    let tipo = inf.tpevento();
    let chave = inf.chnfe();
    let emitente = mid(chave, 6, 14);
    let evento = instante(inf.dhevento());
    // A data principal é obrigatória; a do hash, não. Nenhuma pode ser posterior ao evento.
    let datas_validas = |principal, hash| {
        let principal = instante(principal);
        principal.is_some() && principal <= evento && instante(hash) <= evento
    };
    if !chave_valida(chave) || mid(chave, 20, 2) != "55" {
        Some("Informe uma chave válida de NF-e modelo 55 para o evento de entrega.")
    } else if !(1..=99).contains(&inf.nseqevento()) {
        Some("Informe uma sequência de evento entre 1 e 99.")
    } else if inf.cnpj().is_empty() == inf.cpf().is_empty() {
        Some("Informe um único documento do emitente, CNPJ ou CPF.")
    } else if if para_int(mid(chave, 22, 3)) > 909 {
        !cpf_valido(inf.cpf()) || zeros_a_esquerda(inf.cpf(), 14) != emitente
    } else {
        inf.cnpj() != emitente
    } {
        Some("O documento do autor do evento deve corresponder ao emitente da NF-e.")
    } else if inf.corgao() != orgao_evento_entrega(tipo) {
        Some("O órgão de recepção não corresponde ao tipo de evento de entrega.")
    } else if evento.is_none() {
        Some("Informe a data e hora do evento de entrega.")
    } else if tipo == TpEvento::ComprovanteEntregaNFe
        && !datas_validas(det.dhentrega(), det.dhhashcomprovante())
    {
        Some("As datas da entrega e do hash devem ser anteriores ou iguais à data do evento.")
    } else if tipo == TpEvento::InsucessoEntregaNFe
        && !datas_validas(det.dhtentativaentrega(), det.dhhashtentativaentrega())
    {
        Some("As datas da tentativa e do hash devem ser anteriores ou iguais à data do evento.")
    } else {
        None
    }
}

fn validar_dados_manifestacao(inf: &InfEvento) -> Option<&'static str> {
    let chave = inf.chnfe();
    let tipo = inf.tpevento();
    let justificativa = inf.detevento.xjust().chars().count();
    if !formato_de_chave(chave) || mid(chave, 20, 2) != "55" {
        Some("Informe uma chave de acesso de NF-e modelo 55 com 44 posições.")
    } else if !(1..=7).contains(&para_int(mid(chave, 34, 1))) {
        Some("A manifestação exige tpEmis de 1 a 7 na chave da NF-e.")
    } else if inf.cnpj().is_empty() == inf.cpf().is_empty() {
        Some("Informe o CNPJ ou o CPF do destinatário da NF-e.")
    } else if !inf.cpf().is_empty() && !cpf_valido(inf.cpf()) {
        Some("Informe um CPF válido para o destinatário da NF-e.")
    } else if inf.nseqevento() != 1
        && (inf.nseqevento() != 2 || tipo == TpEvento::CienciaOperacaoDest)
    {
        Some("Informe nSeqEvento 1 para Ciência da Operação ou 1 a 2 para manifestação conclusiva.")
    } else if tipo == TpEvento::OperacaoNaoRealizadaDest && !(15..=255).contains(&justificativa) {
        Some("Operação não Realizada exige uma justificativa de 15 a 255 caracteres.")
    } else if !chave_valida(chave) {
        Some("Informe uma chave da NF-e com dígito verificador válido.")
    } else {
        None
    }
}

fn validar_dados_rtc(inf: &InfEvento) -> Result<(), String> {
    let det = &inf.detevento;
    let rtc = &det.rtc;
    let tipo = inf.tpevento();
    let chave = inf.chnfe();
    let modelo = mid(chave, 20, 2);
    let aut = rtc.tpeventoaut();
    let estornado = evento_estornado(tipo);
    let erro = if !formato_de_chave(chave)
        || (modelo != "55" && !(modelo == "65" && inf.rtc_aceita_nfce()))
    {
        "Chave de acesso ou modelo inválido para este evento."
    } else if !chave_valida(chave) {
        "Informe uma chave de acesso com dígito verificador válido."
    } else if !(1..=99).contains(&inf.nseqevento()) {
        "Informe uma sequência de evento entre 1 e 99."
    } else if inf.cnpj().is_empty() == inf.cpf().is_empty() {
        "Informe um único documento do autor do evento, CNPJ ou CPF."
    } else if !inf.cpf().is_empty() && !cpf_valido(inf.cpf()) {
        "Informe um CPF válido para o autor do evento."
    } else if instante(inf.dhevento()).is_none() || det.veraplic().trim().is_empty() {
        "Informe a data e hora do evento e a versão do aplicativo."
    } else if tipo == TpEvento::CancelamentoEvento
        && (aut == TpEvento::CancelamentoEvento || descricao_evento_rtc(aut).is_empty())
    {
        "Informe o tipo do evento do contribuinte a cancelar."
    } else if !itens_rtc_validos(tipo, rtc) {
        "Informe os itens do evento com números únicos de 1 a 990."
    } else if estornado != TpEvento::None && !id_de_evento(rtc.idevento(), estornado, chave) {
        return Err(format!(
            "idEvento deve identificar um evento {} da mesma NF-e: ID + tpEvento + chave + \
             nSeqEvento com dois dígitos.",
            tp_evento_to_str(estornado)
        ));
    } else if !chaves_referenciadas_validas(tipo, rtc) {
        "Informe chaves de acesso válidas em refNFe; no evento 112160, de 1 a 99 NF-e modelo 55 \
         por item."
    } else if tipo == TpEvento::ParticipacaoConsorcio
        && let Some(erro) = erro_participacao(&rtc.gpercparticipacao)
    {
        erro
    } else {
        return Ok(());
    };
    Err(erro.into())
}

/// Tipo do evento apontado por `idEvento` nos estornos que o exigem (NT 2026.011).
fn evento_estornado(tipo: TpEvento) -> TpEvento {
    match tipo {
        TpEvento::EstornoCreditoPresumidoEvento => TpEvento::ApropriacaoCreditoPresumido,
        TpEvento::EstornoCreditoCombustivel => TpEvento::CreditoCombustivel,
        TpEvento::EstornoCreditoAtividadeSolicitacao => TpEvento::CreditoAtividadeAdquirente,
        _ => TpEvento::None,
    }
}

/// Confere o grupo de itens dos eventos da RTC que o exigem.
fn itens_rtc_validos(tipo: TpEvento, rtc: &DetEventoRTC) -> bool {
    macro_rules! itens {
        ($grupo:ident) => {
            !rtc.$grupo.is_empty()
                && numeros_unicos(rtc.$grupo.iter().map(|item| item.nitem()), 990)
        };
    }
    match tipo {
        TpEvento::ImportacaoSemIsencao => itens!(gconsumo),
        TpEvento::PerecimentoFornecedor | TpEvento::PerecimentoAdquirente => itens!(gperecimento),
        TpEvento::FornecimentoNaoRealizado => itens!(gitemnaofornecido),
        TpEvento::ImobilizacaoItem => itens!(gimobilizacao),
        TpEvento::CreditoCombustivel | TpEvento::EstornoCreditoCombustivel => {
            itens!(gconsumocomb)
        }
        TpEvento::CreditoAtividadeAdquirente
        | TpEvento::EstornoCreditoAtividadeSolicitacao
        | TpEvento::EstornoCreditoAtividadeAutomatico
        | TpEvento::EstornoCreditoGenerico => itens!(gcredito),
        TpEvento::ApropriacaoCreditoPresumido => itens!(gcredpresoper),
        // Só se informa gTribRegular para retificar a NF-e; sem itens, o evento apenas declara a
        // não internalização.
        TpEvento::DeclaracaoBemNaoInternalizado => {
            rtc.gtribregular.is_empty() || itens!(gtribregular)
        }
        TpEvento::InformacaoPagamentoAntecipado => itens!(gpagantecipado),
        TpEvento::EstornoCreditoPresumidoNota | TpEvento::EstornoCreditoPresumidoEvento => {
            itens!(gcredpresoperestorno)
        }
        TpEvento::CreditoCBSDevolucao => itens!(gcreditocbs),
        TpEvento::DeclaracaoIBSAreaIncentivada => itens!(gtribibs),
        _ => true,
    }
}

/// Confere as chaves citadas nos itens dos eventos 112130 e 112160 (RV 1348 da NT 2026.011).
fn chaves_referenciadas_validas(tipo: TpEvento, rtc: &DetEventoRTC) -> bool {
    match tipo {
        TpEvento::PerecimentoFornecedor => rtc
            .gperecimento
            .iter()
            .flat_map(|item| item.gcontroleestoque.gestornocred.iter())
            .all(|estorno| chave_valida(estorno.refnfe())),
        TpEvento::InformacaoPagamentoAntecipado => rtc.gpagantecipado.iter().all(|item| {
            (1..=99).contains(&item.grefnfe.count())
                && item.grefnfe.iter().all(|referencia| {
                    chave_valida(referencia.refnfe()) && mid(referencia.refnfe(), 20, 2) == "55"
                })
        }),
        _ => true,
    }
}

/// RV 1362 a 1365 da NT 2026.011, que dependem só dos dados do próprio evento 211180.
fn erro_participacao(participacoes: &Container<GPercParticipacao>) -> Option<&'static str> {
    let mut ocorrencias = HashSet::new();
    let mut entes = HashSet::new();
    // Em décimos de milésimo, para não acumular erro de ponto flutuante.
    let mut soma = 0i64;
    for item in participacoes {
        if !(1..=6000).contains(&item.nocor()) || !ocorrencias.insert(item.nocor()) {
            return Some("Informe nOcor único de 1 a 6000 em cada percentual de participação.");
        }
        let codigos = [item.cufentegov(), item.cmunentegov(), item.cuniao()];
        let informados = codigos.iter().filter(|codigo| **codigo != 0).count();
        if informados != 1 || !matches!(item.cuniao(), 0 | 91) {
            return Some(
                "Informe um único ente por participação: cUFEnteGov, cMunEnteGov ou cUniao igual \
                 a 91.",
            );
        }
        // UF (2 dígitos), União (91) e município (7 dígitos) não têm códigos em comum.
        if !entes.insert(codigos.iter().sum::<i32>()) {
            return Some(
                "O mesmo ente foi informado mais de uma vez nos percentuais de participação.",
            );
        }
        soma += (item.pparticipacao() * 10_000.0).round() as i64;
    }
    if ocorrencias.is_empty() {
        Some("Informe os percentuais de participação dos entes do consórcio.")
    } else if soma != 1_000_000 {
        Some("A soma dos percentuais de participação deve ser 100.")
    } else {
        None
    }
}

fn iso(data: Option<&str>) -> String {
    data_para_str(data, FormatoData::Iso)
}

fn dia(data: Option<&str>) -> String {
    data_para_str(data, FormatoData::Data)
}

fn opcional(xml: &mut XmlEscritor, nome: &str, valor: &str) {
    if !valor.is_empty() {
        xml.texto(nome, valor);
    }
}

fn numero(xml: &mut XmlEscritor, nome: &str, valor: f64, casas: usize) {
    xml.texto(nome, &decimal(valor, casas));
}

/// Escreve o que vem depois de `descEvento`, conforme o tipo do evento.
fn escrever_detalhe(xml: &mut XmlEscritor, inf: &InfEvento) {
    let det = &inf.detevento;
    let tipo = inf.tpevento();
    let uf_da_chave = mid(inf.chnfe(), 0, 2);
    if !descricao_evento_rtc(tipo).is_empty() {
        xml.texto("cOrgaoAutor", &det.corgaoautor().to_string());
        if tipo != TpEvento::CancelamentoEvento {
            xml.texto("tpAutor", tp_autor_to_str(det.tpautor()));
        }
        xml.texto("verAplic", det.veraplic());
        escrever_detalhe_rtc(xml, tipo, det);
        return;
    }
    match tipo {
        TpEvento::ComprovanteEntregaNFe | TpEvento::CancelComprovanteEntregaNFe => {
            xml.texto("cOrgaoAutor", uf_da_chave);
            xml.texto("tpAutor", "1");
            xml.texto("verAplic", det.veraplic());
        }
        TpEvento::InsucessoEntregaNFe | TpEvento::CancelInsucessoEntregaNFe => {
            xml.texto("cOrgaoAutor", uf_da_chave);
            xml.texto("verAplic", det.veraplic());
        }
        TpEvento::EPEC => escrever_epec(xml, uf_da_chave, det),
        TpEvento::ConfirmacaoOperacaoDest
        | TpEvento::CienciaOperacaoDest
        | TpEvento::DesconhecimentoOperacaoDest => {}
        TpEvento::OperacaoNaoRealizadaDest => xml.texto("xJust", det.xjust()),
        _ => escrever_campos_gerais(xml, tipo, det),
    }
    match tipo {
        TpEvento::PedidoProrrogacao1 | TpEvento::PedidoProrrogacao2 => {
            for item in &det.itempedido {
                xml.abrir("itemPedido");
                xml.atributo("numItem", &item.numitem().to_string());
                numero(xml, "qtdeItem", item.qtdeitem(), 4);
                xml.fechar();
            }
        }
        TpEvento::AtorInteressadoNFeTransp => {
            xml.abrir("autXML");
            opcional(xml, "CNPJ", det.autxml.cnpj());
            opcional(xml, "CPF", det.autxml.cpf());
            xml.fechar();
            opcional(
                xml,
                "tpAutorizacao",
                tp_autorizacao_to_str(det.tpautorizacao()),
            );
            opcional(xml, "xCondUso", det.xconduso());
        }
        TpEvento::ComprovanteEntregaNFe => {
            opcional(xml, "dhEntrega", &iso(det.dhentrega()));
            opcional(xml, "nDoc", det.ndoc());
            opcional(xml, "xNome", det.xnome());
            opcional(xml, "latGPS", det.latgps());
            opcional(xml, "longGPS", det.longgps());
            opcional(xml, "hashComprovante", det.hashcomprovante());
            opcional(xml, "dhHashComprovante", &iso(det.dhhashcomprovante()));
        }
        TpEvento::InsucessoEntregaNFe => {
            xml.texto("dhTentativaEntrega", &iso(det.dhtentativaentrega()));
            if det.ntentativa() > 0 {
                xml.texto("nTentativa", &det.ntentativa().to_string());
            }
            xml.texto("tpMotivo", tp_motivo_to_str(det.tpmotivo()));
            if det.tpmotivo() == TpMotivo::Outros {
                xml.texto("xJustMotivo", det.xjustmotivo());
            }
            opcional(xml, "latGPS", det.latgps());
            opcional(xml, "longGPS", det.longgps());
            xml.texto("hashTentativaEntrega", det.hashtentativaentrega());
            opcional(
                xml,
                "dhHashTentativaEntrega",
                &iso(det.dhhashtentativaentrega()),
            );
        }
        TpEvento::ECONF => {
            for pagamento in &det.detpag {
                escrever_pagamento(xml, pagamento);
            }
        }
        TpEvento::CancelInsucessoEntregaNFe
        | TpEvento::CancelComprovanteEntregaNFe
        | TpEvento::CancelECONF => xml.texto("nProtEvento", det.nprotevento()),
        _ => {}
    }
}

fn escrever_campos_gerais(xml: &mut XmlEscritor, tipo: TpEvento, det: &DetEvento) {
    if det.corgaoautor() > 0 {
        xml.texto("cOrgaoAutor", &det.corgaoautor().to_string());
    }
    opcional(xml, "tpAutor", tp_autor_to_str(det.tpautor()));
    opcional(xml, "verAplic", det.veraplic());
    if cancel_prorrogacao(tipo) {
        xml.texto("idPedidoCancelado", det.idpedidocancelado());
    }
    opcional(xml, "nProt", det.nprot());
    opcional(xml, "xJust", det.xjust());
    opcional(xml, "chNFeRef", det.chnferef());
    if tipo == TpEvento::CartaCorrecao {
        xml.texto("xCorrecao", det.xcorrecao());
        xml.texto("xCondUso", det.xconduso());
    }
    opcional(xml, "dhEmi", &iso(det.dhemi()));
    opcional(xml, "tpNF", tp_nf_to_str(det.tpnf()));
    opcional(xml, "IE", det.ie());
}

fn escrever_epec(xml: &mut XmlEscritor, uf_da_chave: &str, det: &DetEvento) {
    let dest = &det.dest;
    xml.texto("cOrgaoAutor", uf_da_chave);
    xml.texto("tpAutor", "1");
    xml.texto("verAplic", det.veraplic());
    xml.texto("dhEmi", &iso(det.dhemi()));
    xml.texto("tpNF", tp_nf_to_str(det.tpnf()));
    xml.texto("IE", det.ie());

    xml.abrir("dest");
    let uf = uf_do_destinatario(dest.uf());
    xml.texto("UF", uf);
    if !dest.cnpj().is_empty() {
        xml.texto("CNPJ", dest.cnpj());
    } else if !dest.cpf().is_empty() {
        xml.texto("CPF", dest.cpf());
    } else {
        xml.texto("idEstrangeiro", dest.idestrangeiro());
    }
    let ie = dest.ie().trim();
    if uf != "EX" && !ie.eq_ignore_ascii_case("ISENTO") {
        opcional(xml, "IE", ie);
    }
    // O e110140NFe_v1.00.xsd exige os totais em dest; a tabela 5-43 do MOC os mostra fora.
    numero(xml, "vNF", det.vnf(), 2);
    numero(xml, "vICMS", det.vicms(), 2);
    numero(xml, "vST", det.vst(), 2);
    xml.fechar();
}

/// Conciliação financeira (NT 2024.002).
fn escrever_pagamento(xml: &mut XmlEscritor, pagamento: &DetPag) {
    let uf = |uf: UF| {
        if uf == UF::None { "" } else { uf_to_str(uf) }
    };
    xml.abrir("detPag");
    if pagamento.indpag() != IndPag::None {
        xml.texto("indPag", ind_pag_to_str(pagamento.indpag()));
    }
    xml.texto("tPag", t_pag_to_str(pagamento.tpag()));
    opcional(xml, "xPag", pagamento.xpag());
    numero(xml, "vPag", pagamento.vpag(), 2);
    xml.texto("dPag", &dia(pagamento.dpag()));
    opcional(xml, "CNPJPag", pagamento.cnpjpag());
    opcional(xml, "UFPag", uf(pagamento.ufpag()));
    opcional(xml, "CNPJIF", pagamento.card.cnpj());
    if pagamento.card.tband() != TBand::None {
        xml.texto("tBand", t_band_to_str(pagamento.card.tband()));
    }
    opcional(xml, "cAut", pagamento.card.caut());
    opcional(xml, "CNPJReceb", pagamento.cnpjreceb());
    opcional(xml, "UFReceb", uf(pagamento.ufreceb()));
    xml.fechar();
}

fn abrir_item(xml: &mut XmlEscritor, grupo: &str, item: i32) {
    xml.abrir(grupo);
    xml.atributo("nItem", &item.to_string());
}

/// Grupo de item com os créditos e o controle de estoque, comum a vários eventos da RTC.
fn escrever_item_com_estoque(
    xml: &mut XmlEscritor,
    grupo: &str,
    (item, vibs, vcbs): (i32, f64, f64),
    (tag_quantidade, quantidade): (&str, f64),
    (tag_unidade, unidade): (&str, &str),
) {
    abrir_item(xml, grupo, item);
    numero(xml, "vIBS", vibs, 2);
    numero(xml, "vCBS", vcbs, 2);
    xml.abrir("gControleEstoque");
    numero(xml, tag_quantidade, quantidade, 4);
    xml.texto(tag_unidade, unidade);
    xml.fechar();
    xml.fechar();
}

fn escrever_credito_presumido(
    xml: &mut XmlEscritor,
    grupo: &str,
    credito: &CreditoPresumidoEvento,
) {
    xml.abrir(grupo);
    numero(xml, "pCredPres", credito.pcredpres(), 4);
    numero(xml, "vCredPres", credito.vcredpres(), 2);
    xml.fechar();
}

fn escrever_perecimento(xml: &mut XmlEscritor, item: &GPerecimento, fornecedor: bool) {
    let estoque = &item.gcontroleestoque;
    abrir_item(xml, "gPerecimento", item.nitem());
    numero(xml, "vIBS", item.vibs(), 2);
    numero(xml, "vCBS", item.vcbs(), 2);
    if fornecedor && item.vis() > 0.0 {
        numero(xml, "vIS", item.vis(), 2);
    }
    xml.abrir("gControleEstoque");
    numero(xml, "qPerecimento", estoque.qperecimento(), 4);
    xml.texto("uPerecimento", estoque.uperecimento());
    // Crédito a estornar, somente no 112130: gEstornoCred (NT 2026.011) ou o leiaute anterior.
    if fornecedor && estoque.gestornocred.is_empty() {
        numero(xml, "vIBS", estoque.vibs(), 2);
        numero(xml, "vCBS", estoque.vcbs(), 2);
    } else if fornecedor {
        for estorno in &estoque.gestornocred {
            xml.abrir("gEstornoCred");
            xml.texto("refNFe", estorno.refnfe());
            numero(xml, "vIBS", estorno.vibs(), 2);
            numero(xml, "vCBS", estorno.vcbs(), 2);
            xml.fechar();
        }
    }
    xml.fechar();
    xml.fechar();
}

fn escrever_detalhe_rtc(xml: &mut XmlEscritor, tipo: TpEvento, det: &DetEvento) {
    let rtc = &det.rtc;
    match tipo {
        TpEvento::CancelamentoEvento => {
            xml.texto("tpEventoAut", tp_evento_to_str(rtc.tpeventoaut()));
            xml.texto("nProtEvento", det.nprotevento());
        }
        TpEvento::VinculacaoPagamento => {
            xml.texto("nProt", det.nprot());
            xml.abrir("gPgto");
            xml.atributo("idTransacao", rtc.gpgto.idtransacao());
            xml.texto("tpMeioPgto", rtc.gpgto.tpmeiopgto());
            xml.texto("CNPJReceb", rtc.gpgto.cnpjreceb());
            xml.texto("CNPJBasePSP", rtc.gpgto.cnpjbasepsp());
            xml.fechar();
        }
        TpEvento::PagamentoIntegral => xml.texto("indQuitacao", "1"),
        TpEvento::AtualizacaoPrevisaoEntrega => {
            xml.texto("dPrevEntrega", &dia(rtc.dpreventrega()));
        }
        TpEvento::AceiteDebito
        | TpEvento::AceiteCredito
        | TpEvento::ManifestacaoTransferenciaIBS
        | TpEvento::ManifestacaoTransferenciaCBS => {
            xml.texto("indAceitacao", &rtc.indaceitacao().to_string());
        }
        TpEvento::ApropriacaoCreditoPresumido => {
            for item in &rtc.gcredpresoper {
                abrir_item(xml, "gCredPresOper", item.nitem());
                numero(xml, "vBCCredPres", item.vbccredpres(), 2);
                xml.texto("cCredPres", item.ccredpres());
                if let Some(credito) = &item.gibscredpres {
                    escrever_credito_presumido(xml, "gIBSCredPres", credito);
                }
                if let Some(credito) = &item.gcbscredpres {
                    escrever_credito_presumido(xml, "gCBSCredPres", credito);
                }
                xml.fechar();
            }
            opcional(xml, "xDecPag", rtc.xdecpag());
        }
        TpEvento::ImportacaoSemIsencao => {
            for item in &rtc.gconsumo {
                let estoque = &item.gcontroleestoque;
                escrever_item_com_estoque(
                    xml,
                    "gConsumo",
                    (item.nitem(), item.vibs(), item.vcbs()),
                    ("qtde", estoque.qtde()),
                    ("unidade", estoque.unidade()),
                );
            }
        }
        TpEvento::PerecimentoFornecedor | TpEvento::PerecimentoAdquirente => {
            opcional(xml, "dPerda", &dia(rtc.dperda()));
            for item in &rtc.gperecimento {
                escrever_perecimento(xml, item, tipo == TpEvento::PerecimentoFornecedor);
            }
        }
        TpEvento::FornecimentoNaoRealizado => {
            for item in &rtc.gitemnaofornecido {
                let estoque = &item.gcontroleestoque;
                escrever_item_com_estoque(
                    xml,
                    "gItemNaoFornecido",
                    (item.nitem(), item.vibs(), item.vcbs()),
                    ("qNaoFornecida", estoque.qnaofornecida()),
                    ("uNaoFornecida", estoque.unaofornecida()),
                );
            }
        }
        TpEvento::ImobilizacaoItem => {
            for item in &rtc.gimobilizacao {
                let estoque = &item.gcontroleestoque;
                escrever_item_com_estoque(
                    xml,
                    "gImobilizacao",
                    (item.nitem(), item.vibs(), item.vcbs()),
                    ("qImobilizado", estoque.qimobilizado()),
                    ("uImobilizado", estoque.uimobilizado()),
                );
            }
        }
        TpEvento::CreditoCombustivel | TpEvento::EstornoCreditoCombustivel => {
            if tipo == TpEvento::EstornoCreditoCombustivel {
                xml.texto("idEvento", rtc.idevento());
            }
            for item in &rtc.gconsumocomb {
                let estoque = &item.gcontroleestoque;
                escrever_item_com_estoque(
                    xml,
                    "gConsumoComb",
                    (item.nitem(), item.vibs(), item.vcbs()),
                    ("qComb", estoque.qcomb()),
                    ("uComb", estoque.ucomb()),
                );
            }
        }
        TpEvento::CreditoAtividadeAdquirente
        | TpEvento::EstornoCreditoAtividadeSolicitacao
        | TpEvento::EstornoCreditoAtividadeAutomatico
        | TpEvento::EstornoCreditoGenerico => {
            if tipo == TpEvento::EstornoCreditoAtividadeSolicitacao {
                xml.texto("idEvento", rtc.idevento());
            }
            for item in &rtc.gcredito {
                abrir_item(xml, "gCredito", item.nitem());
                numero(xml, "vCredIBS", item.vcredibs(), 2);
                numero(xml, "vCredCBS", item.vcredcbs(), 2);
                if tipo == TpEvento::EstornoCreditoGenerico {
                    xml.texto("cMotivo", c_motivo_estorno_to_str(item.cmotivo()));
                    xml.texto("xMotivo", item.xmotivo());
                }
                xml.fechar();
            }
        }
        TpEvento::DeclaracaoBemNaoInternalizado => {
            // Único valor do leiaute: 0=não internalizado.
            xml.texto("indInternalizacao", "0");
            for item in &rtc.gtribregular {
                abrir_item(xml, "gTribRegular", item.nitem());
                xml.texto("CSTReg", item.cstreg());
                xml.texto("cClassTribReg", item.cclasstribreg());
                numero(xml, "pAliqEfetRegIBSUF", item.paliqefetregibsuf(), 4);
                numero(xml, "vTribRegIBSUF", item.vtribregibsuf(), 2);
                numero(xml, "pAliqEfetRegIBSMun", item.paliqefetregibsmun(), 4);
                numero(xml, "vTribRegIBSMun", item.vtribregibsmun(), 2);
                numero(xml, "pAliqEfetRegCBS", item.paliqefetregcbs(), 4);
                numero(xml, "vTribRegCBS", item.vtribregcbs(), 2);
                xml.fechar();
            }
        }
        TpEvento::InformacaoPagamentoAntecipado => {
            for item in &rtc.gpagantecipado {
                abrir_item(xml, "gPagAntecipado", item.nitem());
                for referencia in &item.grefnfe {
                    xml.abrir("gRefNFe");
                    xml.texto("refNFe", referencia.refnfe());
                    xml.fechar();
                }
                xml.fechar();
            }
        }
        TpEvento::EstornoCreditoPresumidoNota | TpEvento::EstornoCreditoPresumidoEvento => {
            if tipo == TpEvento::EstornoCreditoPresumidoEvento {
                xml.texto("idEvento", rtc.idevento());
            }
            for item in &rtc.gcredpresoperestorno {
                abrir_item(xml, "gCredPresOper", item.nitem());
                numero(xml, "vCredPresIBS", item.vcredpresibs(), 2);
                numero(xml, "vCredPresCBS", item.vcredprescbs(), 2);
                xml.fechar();
            }
        }
        TpEvento::CreditoCBSDevolucao => {
            for item in &rtc.gcreditocbs {
                abrir_item(xml, "gCreditoCBS", item.nitem());
                numero(xml, "vCredCBS", item.vcredcbs(), 2);
                xml.fechar();
            }
        }
        TpEvento::DeclaracaoIBSAreaIncentivada => {
            xml.texto("indInternalizacao", "0");
            for item in &rtc.gtribibs {
                abrir_item(xml, "gTribIBS", item.nitem());
                numero(xml, "vBC", item.vbc(), 2);
                xml.texto("CST", item.cst());
                xml.texto("cClassTrib", item.cclasstrib());
                numero(xml, "pAliqEfetIBSUF", item.paliqefetibsuf(), 4);
                numero(xml, "vTribIBSUF", item.vtribibsuf(), 2);
                numero(xml, "pAliqEfetIBSMun", item.paliqefetibsmun(), 4);
                numero(xml, "vTribIBSMun", item.vtribibsmun(), 2);
                xml.fechar();
            }
        }
        TpEvento::ParticipacaoConsorcio => {
            for item in &rtc.gpercparticipacao {
                xml.abrir("gPercParticipacao");
                xml.atributo("nOcor", &item.nocor().to_string());
                let entes = [
                    ("cUFEnteGov", item.cufentegov()),
                    ("cMunEnteGov", item.cmunentegov()),
                    ("cUniao", item.cuniao()),
                ];
                if let Some((nome, codigo)) = entes.into_iter().find(|(_, codigo)| *codigo != 0) {
                    xml.texto(nome, &codigo.to_string());
                }
                numero(xml, "pParticipacao", item.pparticipacao(), 4);
                xml.fechar();
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod testes {
    use std::{fs, path::Path};

    use super::*;
    use crate::convnf::CMotivoEstorno;
    use crate::rust_nfe::eventos::leitura::ler_proc_evento;

    const CNPJ: &str = "12345678000195";

    fn chave(modelo: &str) -> String {
        let chave = format!("112612{CNPJ}{modelo}001000000001100000001");
        format!("{chave}{}", crate::base::utilitario::dv_modulo11(&chave))
    }

    fn evento(tipo: TpEvento) -> TEvento {
        let mut evento = TEvento::default();
        evento.set_versao("1.00");
        let inf = &mut evento.infevento;
        inf.set_corgao(92);
        inf.set_tpamb(crate::base::convdf::TpAmb::Homologacao);
        inf.set_cnpj(CNPJ);
        inf.set_chnfe(chave("55"));
        inf.set_dhevento(Some("2026-12-24T10:00:00-04:00".into()));
        inf.set_tpevento(tipo);
        inf.set_nseqevento(1);
        inf.set_verevento("1.00");
        inf.detevento.set_corgaoautor(11);
        inf.detevento.set_tpautor(TpAutor::EmpresaEmitente);
        inf.detevento.set_veraplic("RustNFe");
        inf.detevento.set_nprot("111260000000001");
        inf.detevento.set_nprotevento("111260000000001");
        let id = inf.compor_id();
        inf.set_id(id);
        evento
    }

    fn config() -> Option<ConfigNFe> {
        let mut config = ConfigNFe::default();
        config
            .arquivos
            .set_caminho_schema(std::env::var("RUSTNFE_SCHEMAS_DIR").ok()?);
        Some(config)
    }

    fn xmls(pasta: &Path, saida: &mut Vec<std::path::PathBuf>) {
        for item in fs::read_dir(pasta).into_iter().flatten().flatten() {
            let caminho = item.path();
            if caminho.is_dir() {
                xmls(&caminho, saida);
            } else if caminho.to_string_lossy().ends_with("-procEventoNFe.xml") {
                saida.push(caminho);
            }
        }
    }

    /// Lê eventos reais e confere se o XML gerado de novo é idêntico ao assinado.
    #[test]
    fn regera_eventos_reais() {
        let Ok(pasta) = std::env::var("RUSTNFE_XML_DIR") else {
            return;
        };
        let mut arquivos = Vec::new();
        xmls(Path::new(&pasta), &mut arquivos);
        let mut diferentes = Vec::new();
        for arquivo in &arquivos {
            let texto = fs::read_to_string(arquivo).unwrap();
            let mut proc = ler_proc_evento(&mut XmlLeitor::new(&texto).unwrap());
            let inicio = texto.find("<evento").unwrap();
            let fim = texto.find("<Signature").unwrap();
            proc.evento.gerar_xml();
            let gerado = if proc.evento.erro().is_empty() {
                proc.evento.xml_original().to_string()
            } else {
                // O cancelamento da nota não passa por TEvento, mas usa os mesmos campos gerais.
                proc.evento.escrever()
            };
            let gerado = gerado.trim_end_matches("</evento>");
            // Os grupos por item da RTC são gerados, mas não lidos, como na CppNFe.
            let com_itens = !descricao_evento_rtc(proc.evento.infevento.tpevento()).is_empty()
                && texto.contains(" nItem=");
            if !com_itens && gerado != &texto[inicio..fim] {
                diferentes.push(format!(
                    "{}: {}\n{gerado}",
                    proc.evento.infevento.tpevento() as i32,
                    proc.evento.erro()
                ));
            }
        }
        eprintln!(
            "{} eventos lidos, {} diferentes",
            arquivos.len(),
            diferentes.len()
        );
        assert!(diferentes.is_empty(), "{}", diferentes.join("\n\n"));
    }

    #[test]
    fn detalhes_da_rtc_seguem_os_schemas() {
        let Some(config) = config() else {
            return;
        };
        let mut eventos = Vec::new();
        macro_rules! caso {
            ($tipo:ident, |$rtc:ident| $corpo:block) => {{
                let mut novo = evento(TpEvento::$tipo);
                {
                    let $rtc = &mut novo.infevento.detevento.rtc;
                    $corpo
                }
                eventos.push(novo);
            }};
        }
        macro_rules! item {
            ($grupo:expr, $quantidade:ident, $unidade:ident) => {{
                let item = &mut $grupo.obj;
                item.set_nitem(1);
                item.set_vibs(1.5);
                item.set_vcbs(2.25);
                item.gcontroleestoque.$quantidade(3.0);
                item.gcontroleestoque.$unidade("UN");
                $grupo.add();
            }};
        }
        caso!(CancelamentoEvento, |rtc| {
            rtc.set_tpeventoaut(TpEvento::ImobilizacaoItem);
        });
        caso!(PagamentoIntegral, |_rtc| {});
        caso!(AtualizacaoPrevisaoEntrega, |rtc| {
            rtc.set_dpreventrega(Some("2026-12-30".into()));
        });
        caso!(AceiteDebito, |rtc| {
            rtc.set_indaceitacao(1);
        });
        caso!(ManifestacaoTransferenciaIBS, |rtc| {
            rtc.set_indaceitacao(1);
        });
        caso!(ManifestacaoTransferenciaCBS, |rtc| {
            rtc.set_indaceitacao(0);
        });
        caso!(ImportacaoSemIsencao, |rtc| {
            item!(rtc.gconsumo, set_qtde, set_unidade);
        });
        caso!(PerecimentoFornecedor, |rtc| {
            item!(rtc.gperecimento, set_qperecimento, set_uperecimento);
        });
        caso!(PerecimentoAdquirente, |rtc| {
            item!(rtc.gperecimento, set_qperecimento, set_uperecimento);
        });
        caso!(FornecimentoNaoRealizado, |rtc| {
            item!(rtc.gitemnaofornecido, set_qnaofornecida, set_unaofornecida);
        });
        caso!(ImobilizacaoItem, |rtc| {
            item!(rtc.gimobilizacao, set_qimobilizado, set_uimobilizado);
        });
        caso!(CreditoCombustivel, |rtc| {
            item!(rtc.gconsumocomb, set_qcomb, set_ucomb);
        });
        caso!(CreditoAtividadeAdquirente, |rtc| {
            rtc.gcredito.obj.set_nitem(1);
            rtc.gcredito.obj.set_vcredibs(1.0);
            rtc.gcredito.add();
        });
        let mut falhas = Vec::new();
        for evento in &mut eventos {
            let tipo = evento.infevento.tpevento();
            // O autor de cada evento é fixo no schema.
            let aceito = ["1", "2", "3", "8"].into_iter().any(|autor| {
                let autor = crate::convnf::str_to_tp_autor(autor);
                evento.infevento.detevento.set_tpautor(autor);
                evento.gerar_xml() && evento.validar_detalhe_rtc(&config)
            });
            if !aceito {
                falhas.push(format!(
                    "{}: {}\n{}",
                    tipo as i32,
                    evento.erro(),
                    evento.xml_original()
                ));
            }
        }
        assert!(falhas.is_empty(), "{}", falhas.join("\n"));
    }

    #[test]
    fn recusa_dados_de_evento_da_rtc() {
        let mut novo = evento(TpEvento::EstornoCreditoGenerico);
        assert!(!novo.gerar_xml());
        let itens = &mut novo.infevento.detevento.rtc.gcredito;
        itens.obj.set_nitem(1);
        itens.obj.set_cmotivo(CMotivoEstorno::None);
        itens.add();
        assert!(novo.gerar_xml(), "{}", novo.erro());
        let repetido = novo.infevento.detevento.rtc.gcredito[0].clone();
        novo.infevento.detevento.rtc.gcredito.add_item(repetido);
        assert!(!novo.gerar_xml());

        let mut consorcio = evento(TpEvento::ParticipacaoConsorcio);
        let mut participar = |ocorrencia, uf, percentual| {
            let grupo = &mut consorcio.infevento.detevento.rtc.gpercparticipacao;
            grupo.obj.set_nocor(ocorrencia);
            grupo.obj.set_cufentegov(uf);
            grupo.obj.set_pparticipacao(percentual);
            grupo.add();
        };
        participar(1, 11, 33.3333);
        participar(2, 35, 66.6667);
        assert!(consorcio.gerar_xml(), "{}", consorcio.erro());
        consorcio
            .infevento
            .detevento
            .rtc
            .gpercparticipacao
            .value_mut(0)
            .unwrap()
            .set_pparticipacao(33.0);
        assert!(!consorcio.gerar_xml());
    }

    #[test]
    fn manifestacao_exige_justificativa_e_sequencia() {
        let mut novo = evento(TpEvento::OperacaoNaoRealizadaDest);
        assert!(!novo.gerar_xml());
        novo.infevento
            .detevento
            .set_xjust("Mercadoria recusada na entrega");
        assert!(novo.gerar_xml(), "{}", novo.erro());
        assert!(
            novo.xml_original().contains(
                "<descEvento>Operacao nao Realizada</descEvento><xJust>Mercadoria recusada"
            )
        );
        novo.infevento.set_nseqevento(3);
        assert!(!novo.gerar_xml());
    }

    #[test]
    fn eventos_do_fisco_nao_sao_gerados() {
        for tipo in [
            TpEvento::FiscoPedidoProrrogacao1,
            TpEvento::TributacaoSimplesNacional,
            TpEvento::NFeReferenciada,
            TpEvento::None,
        ] {
            assert!(!evento(tipo).gerar_xml());
        }
    }
}
