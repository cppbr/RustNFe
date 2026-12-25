// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

//! Tipos fiscais e conversões textuais da NF-e e da NFC-e.

// A mesma tabela define o texto emitido e os códigos aceitos na leitura.
macro_rules! codigos {
    (
        $tipo:ident, $para_texto:ident, $do_texto:ident, $fallback:ident;
        $($variante:ident = $valor:expr => $codigo:literal $(| $alias:literal)*,)+
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[repr(i32)]
        pub enum $tipo {
            $($variante = $valor,)+
        }

        impl Default for $tipo {
            fn default() -> Self {
                Self::$fallback
            }
        }

        pub const fn $para_texto(valor: $tipo) -> &'static str {
            match valor {
                $($tipo::$variante => $codigo,)+
            }
        }

        pub fn $do_texto(texto: &str) -> $tipo {
            match texto {
                $($codigo $(| $alias)* => $tipo::$variante,)+
                _ => $tipo::$fallback,
            }
        }
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(i32)]
pub enum WebServicesNF {
    #[default]
    None = -1,
    NFeInutilizacao = 0,
    NFeConsultaProtocolo = 1,
    NFeStatusServico = 2,
    NFeConsultaCadastro = 3,
    NFeRecepcaoEvento = 4,
    NFeAutorizacao = 5,
    NFeRetAutorizacao = 6,
    NFeDistribuicaoDFe = 7,
}

codigos! {
    VersaoNF, versao_nf_to_str, str_to_versao_nf, None;
    None = -1 => "",
    V400 = 0 => "4.00",
}

codigos! {
    VersaoQrCodeNF, versao_qr_code_nf_to_str, str_to_versao_qr_code_nf, None;
    None = -1 => "",
    V200 = 0 => "2.00" | "2",
    V300 = 1 => "3.00" | "3",
}

codigos! {
    IndSinc, ind_sinc_to_str, str_to_ind_sinc, Sim;
    Nao = 0 => "0",
    Sim = 1 => "1",
}

codigos! {
    TpNF, tp_nf_to_str, str_to_tp_nf, None;
    None = -1 => "",
    Entrada = 0 => "0",
    Saida = 1 => "1",
}

codigos! {
    IdDest, id_dest_to_str, str_to_id_dest, None;
    None = -1 => "",
    Interna = 1 => "1",
    Interestadual = 2 => "2",
    Exterior = 3 => "3",
}

codigos! {
    TpImp, tp_imp_to_str, str_to_tp_imp, None;
    None = -1 => "",
    SemGeracao = 0 => "0",
    Retrato = 1 => "1",
    Paisagem = 2 => "2",
    Simplificado = 3 => "3",
    NFCe = 4 => "4",
    MsgEletronica = 5 => "5",
    SimplificadoTipo2 = 6 => "6",
}

codigos! {
    TpEmis, tp_emis_to_str, str_to_tp_emis, None;
    None = -1 => "",
    Normal = 1 => "1",
    ContingenciaFsia = 2 => "2",
    RegimeEspecialNffNaoUsarEste = 3 => "3",
    ContingenciaEpec = 4 => "4",
    ContingenciaFsda = 5 => "5",
    ContingenciaSvcan = 6 => "6",
    ContingenciaSvcrs = 7 => "7",
    ContingenciaSvcsp = 8 => "8",
    ContingenciaOffline = 9 => "9",
}

impl TpEmis {
    pub const CONTINGENCIA_NFCE: Self = Self::ContingenciaOffline;
}

codigos! {
    FinNFe, fin_nfe_to_str, str_to_fin_nfe, None;
    None = -1 => "",
    Normal = 1 => "1",
    Complementar = 2 => "2",
    Ajuste = 3 => "3",
    Devolucao = 4 => "4",
    NotaCredito = 5 => "5",
    NotaDebito = 6 => "6",
}

codigos! {
    TpNFDebito, tp_nf_debito_to_str, str_to_tp_nf_debito, None;
    None = -1 => "",
    TransfCreditoCooperativa = 1 => "01",
    AnulacaoCreditoSaidasImunesIsentas = 2 => "02",
    DebitoNotasNaoProcessadas = 3 => "03",
    MultaJuros = 4 => "04",
    TransfCreditoSucessao = 5 => "05",
    PagamentoAntecipado = 6 => "06",
    PerdaEstoque = 7 => "07",
    DesenquadramentoSN = 8 => "08",
    RetornoRecusaParcialEntrega = 9 => "09",
}

codigos! {
    TpNFCredito, tp_nf_credito_to_str, str_to_tp_nf_credito, None;
    None = -1 => "",
    MultaJuros = 1 => "01",
    ApropriacaoCredPresIBSZFM = 2 => "02",
    RetornoRecusaTotalEntrega = 3 => "03",
    ReducaoValores = 4 => "04",
    TransfCreditoSucessao = 5 => "05",
    RetornoRecusaParcialEntrega = 6 => "06",
}

codigos! {
    TpEnteGov, tp_ente_gov_to_str, str_to_tp_ente_gov, None;
    None = -1 => "",
    Uniao = 1 => "1",
    Estado = 2 => "2",
    DistritoFederal = 3 => "3",
    Municipio = 4 => "4",
    ConsorcioPublico = 5 => "5",
    ComiteGestorIBS = 6 => "6",
}

codigos! {
    TpOperGov, tp_oper_gov_to_str, str_to_tp_oper_gov, None;
    None = -1 => "",
    FornecimentoPagamentoPosterior = 1 => "1",
    RecebimentoPagamentoFornecimentoRealizado = 2 => "2",
    FornecimentoPagamentoRealizado = 3 => "3",
    RecebimentoPagamentoFornecimentoPosterior = 4 => "4",
}

codigos! {
    TpCredPresIBSZFM, tp_cred_pres_ibs_zfm_to_str, str_to_tp_cred_pres_ibs_zfm, None;
    None = -1 => "",
    SemCreditoPresumido = 0 => "0",
    BensConsumoFinal = 1 => "1",
    BensCapital = 2 => "2",
    BensIntermediarios = 3 => "3",
    BensInformatica = 4 => "4",
}

codigos! {
    IndBemMovelUsado, ind_bem_movel_usado_to_str, str_to_ind_bem_movel_usado, None;
    None = -1 => "",
    BemMovelUsado = 1 => "1",
    VendaBemCapital = 2 => "2",
    RevendaBemCapital = 3 => "3",
}

codigos! {
    IndDoacao, ind_doacao_to_str, str_to_ind_doacao, None;
    None = -1 => "",
    Doacao = 1 => "1",
}

codigos! {
    TpALCZFMCBS, tp_alc_zfm_cbs_to_str, str_to_tp_alc_zfm_cbs, None;
    None = -1 => "",
    SemProcessoSuframa = 1 => "1",
    ComProcessoSuframa = 2 => "2",
}

codigos! {
    IndFinal, ind_final_to_str, str_to_ind_final, None;
    None = -1 => "",
    Normal = 0 => "0",
    ConsumidorFinal = 1 => "1",
}

codigos! {
    IndPres, ind_pres_to_str, str_to_ind_pres, None;
    None = -1 => "",
    NaoSeAplica = 0 => "0",
    Presencial = 1 => "1",
    PelaInternet = 2 => "2",
    Teleatendimento = 3 => "3",
    EntregaDomicilio = 4 => "4",
    PresencialForaEstabelecimento = 5 => "5",
    Outros = 9 => "9",
}

codigos! {
    IndIntermed, ind_intermed_to_str, str_to_ind_intermed, None;
    None = -1 => "",
    SemIntermediador = 0 => "0",
    SitePlataformaTerceiros = 1 => "1",
}

codigos! {
    ProcEmi, proc_emi_to_str, str_to_proc_emi, None;
    None = -1 => "",
    AplicativoContribuinte = 0 => "0",
    AvulsaFisco = 1 => "1",
    AvulsaContribuinte = 2 => "2",
    ContribuinteAplicativoFisco = 3 => "3",
    ProvedorAssinaturaAutorizacao = 4 => "4",
}

codigos! {
    Crt, crt_to_str, str_to_crt, None;
    None = -1 => "",
    SimplesNacional = 1 => "1",
    SimplesExcesso = 2 => "2",
    RegimeNormal = 3 => "3",
    SimplesMEI = 4 => "4",
}

codigos! {
    IndIEDest, ind_ie_dest_to_str, str_to_ind_ie_dest, None;
    None = -1 => "",
    ContribuinteICMS = 1 => "1",
    ContribuinteIsento = 2 => "2",
    NaoContribuinte = 9 => "9",
}

codigos! {
    IndTot, ind_tot_to_str, str_to_ind_tot, None;
    None = -1 => "",
    NaoCompoeTotalNF = 0 => "0",
    CompoeTotalNF = 1 => "1",
}

codigos! {
    IndEscala, ind_escala_to_str, str_to_ind_escala, None;
    None = -1 => "",
    EscalaRelevante = 0 => "S",
    EscalaNaoRelevante = 1 => "N",
}

codigos! {
    TpViaTransp, tp_via_transp_to_str, str_to_tp_via_transp, None;
    None = -1 => "",
    Maritima = 1 => "1",
    Fluvial = 2 => "2",
    Lacustre = 3 => "3",
    Aerea = 4 => "4",
    Postal = 5 => "5",
    Ferroviaria = 6 => "6",
    Rodoviaria = 7 => "7",
    CondutoRedeTransmissao = 8 => "8",
    MeiosProprios = 9 => "9",
    EntradaSaidaFicta = 10 => "10",
    Courier = 11 => "11",
    EmMaos = 12 => "12",
    PorReboque = 13 => "13",
}

codigos! {
    TpIntermedio, tp_intermedio_to_str, str_to_tp_intermedio, None;
    None = -1 => "",
    ContaPropria = 1 => "1",
    ContaOrdem = 2 => "2",
    Encomenda = 3 => "3",
}

codigos! {
    TpOp, tp_op_to_str, str_to_tp_op, None;
    None = -1 => "",
    Outros = 0 => "0",
    VendaConcessionaria = 1 => "1",
    FaturamentoConsumidorFinal = 2 => "2",
    VendaGrandesConsumidores = 3 => "3",
}

codigos! {
    CondVeic, cond_veic_to_str, str_to_cond_veic, None;
    None = -1 => "",
    Acabado = 1 => "1",
    Inacabado = 2 => "2",
    Semiacabado = 3 => "3",
}

codigos! {
    TpRest, tp_rest_to_str, str_to_tp_rest, None;
    None = -1 => "",
    Naoha = 0 => "0",
    AlienacaoFiduciaria = 1 => "1",
    ArrendamentoMercantil = 2 => "2",
    ReservaDominio = 3 => "3",
    PenhorVeiculos = 4 => "4",
    Outras = 9 => "9",
}

codigos! {
    TpArma, tp_arma_to_str, str_to_tp_arma, None;
    None = -1 => "",
    UsoPermitido = 0 => "0",
    UsoRestrito = 1 => "1",
}

codigos! {
    Orig, orig_to_str, str_to_orig, None;
    None = -1 => "",
    Nacional = 0 => "0",
    EstrangeiraImportacaoDireta = 1 => "1",
    EstrangeiraAdquiridaMercadoInterno = 2 => "2",
    NacionalImportacaoSuperior40InferiorIgual70 = 3 => "3",
    NacionalProcessosProdutivosBasicos = 4 => "4",
    NacionalImportacaoInferiorIgual40 = 5 => "5",
    EstrangeiraImportacaoDiretaSemSimilarNacional = 6 => "6",
    EstrangeiraAdquiridaMercadoInternoSemSimilarNacional = 7 => "7",
    NacionalImportacaoSuperior70 = 8 => "8",
}

codigos! {
    CstICMS, cst_icms_to_str, str_to_cst_icms, None;
    None = -1 => "",
    ICMS00 = 0 => "00",
    ICMS02 = 1 => "02",
    ICMS10 = 2 => "10",
    ICMS15 = 3 => "15",
    ICMS20 = 4 => "20",
    ICMS30 = 5 => "30",
    ICMS40 = 6 => "40",
    ICMS41 = 7 => "41",
    ICMS50 = 8 => "50",
    ICMS51 = 9 => "51",
    ICMS53 = 10 => "53",
    ICMS60 = 11 => "60",
    ICMS61 = 12 => "61",
    ICMS70 = 13 => "70",
    ICMS90 = 14 => "90",
    ICMSPart10 = 15 => "Part10",
    ICMSPart90 = 16 => "Part90",
    ICMSST41 = 17 => "ST41",
    ICMSST60 = 18 => "ST60",
    ICMSPart20 = 19 => "Part20",
}

codigos! {
    CsosnICMS, csosn_icms_to_str, str_to_csosn_icms, None;
    None = -1 => "",
    ICMSSN101 = 101 => "101",
    ICMSSN102 = 102 => "102",
    ICMSSN103 = 103 => "103",
    ICMSSN201 = 201 => "201",
    ICMSSN202 = 202 => "202",
    ICMSSN203 = 203 => "203",
    ICMSSN300 = 300 => "300",
    ICMSSN400 = 400 => "400",
    ICMSSN500 = 500 => "500",
    ICMSSN900 = 900 => "900",
}

codigos! {
    ModBC, mod_bc_to_str, str_to_mod_bc, None;
    None = -1 => "",
    MargemValorAgregado = 0 => "0",
    Pauta = 1 => "1",
    PrecoTabeladoMax = 2 => "2",
    ValorOperacao = 3 => "3",
}

codigos! {
    ModBCST, mod_bc_st_to_str, str_to_mod_bc_st, None;
    None = -1 => "",
    PrecoTabelado = 0 => "0",
    ListaNegativa = 1 => "1",
    ListaPositiva = 2 => "2",
    ListaNeutra = 3 => "3",
    MargemValorAgregado = 4 => "4",
    Pauta = 5 => "5",
    ValorOperacao = 6 => "6",
}

codigos! {
    MotDesICMS, mot_des_icms_to_str, str_to_mot_des_icms, None;
    None = -1 => "",
    Taxi = 1 => "1",
    ProdutorAgropecuario = 3 => "3",
    FrotistaLocadora = 4 => "4",
    DiplomaticoConsular = 5 => "5",
    UtilMotocicletasAmazoniaLivreComercio = 6 => "6",
    Suframa = 7 => "7",
    VendaOrgaoPublico = 8 => "8",
    Outros = 9 => "9",
    DeficienteCondutor = 10 => "10",
    DeficienteNaoCondutor = 11 => "11",
    OrgaoFomento = 12 => "12",
    OlimpiadasRio2016 = 16 => "16",
    SolicitadoPeloFisco = 90 => "90",
}

codigos! {
    CstIPI, cst_ipi_to_str, str_to_cst_ipi, None;
    None = -1 => "",
    IPI00 = 0 => "00",
    IPI01 = 1 => "01",
    IPI02 = 2 => "02",
    IPI03 = 3 => "03",
    IPI04 = 4 => "04",
    IPI05 = 5 => "05",
    IPI49 = 49 => "49",
    IPI50 = 50 => "50",
    IPI51 = 51 => "51",
    IPI52 = 52 => "52",
    IPI53 = 53 => "53",
    IPI54 = 54 => "54",
    IPI55 = 55 => "55",
    IPI99 = 99 => "99",
}

codigos! {
    CstPIS, cst_pis_to_str, str_to_cst_pis, None;
    None = -1 => "",
    PIS01 = 1 => "01",
    PIS02 = 2 => "02",
    PIS03 = 3 => "03",
    PIS04 = 4 => "04",
    PIS05 = 5 => "05",
    PIS06 = 6 => "06",
    PIS07 = 7 => "07",
    PIS08 = 8 => "08",
    PIS09 = 9 => "09",
    PIS49 = 49 => "49",
    PIS50 = 50 => "50",
    PIS51 = 51 => "51",
    PIS52 = 52 => "52",
    PIS53 = 53 => "53",
    PIS54 = 54 => "54",
    PIS55 = 55 => "55",
    PIS56 = 56 => "56",
    PIS60 = 60 => "60",
    PIS61 = 61 => "61",
    PIS62 = 62 => "62",
    PIS63 = 63 => "63",
    PIS64 = 64 => "64",
    PIS65 = 65 => "65",
    PIS66 = 66 => "66",
    PIS67 = 67 => "67",
    PIS70 = 70 => "70",
    PIS71 = 71 => "71",
    PIS72 = 72 => "72",
    PIS73 = 73 => "73",
    PIS74 = 74 => "74",
    PIS75 = 75 => "75",
    PIS98 = 98 => "98",
    PIS99 = 99 => "99",
}

codigos! {
    CstCOFINS, cst_cofins_to_str, str_to_cst_cofins, None;
    None = -1 => "",
    COFINS01 = 1 => "01",
    COFINS02 = 2 => "02",
    COFINS03 = 3 => "03",
    COFINS04 = 4 => "04",
    COFINS05 = 5 => "05",
    COFINS06 = 6 => "06",
    COFINS07 = 7 => "07",
    COFINS08 = 8 => "08",
    COFINS09 = 9 => "09",
    COFINS49 = 49 => "49",
    COFINS50 = 50 => "50",
    COFINS51 = 51 => "51",
    COFINS52 = 52 => "52",
    COFINS53 = 53 => "53",
    COFINS54 = 54 => "54",
    COFINS55 = 55 => "55",
    COFINS56 = 56 => "56",
    COFINS60 = 60 => "60",
    COFINS61 = 61 => "61",
    COFINS62 = 62 => "62",
    COFINS63 = 63 => "63",
    COFINS64 = 64 => "64",
    COFINS65 = 65 => "65",
    COFINS66 = 66 => "66",
    COFINS67 = 67 => "67",
    COFINS70 = 70 => "70",
    COFINS71 = 71 => "71",
    COFINS72 = 72 => "72",
    COFINS73 = 73 => "73",
    COFINS74 = 74 => "74",
    COFINS75 = 75 => "75",
    COFINS98 = 98 => "98",
    COFINS99 = 99 => "99",
}

codigos! {
    IndISS, ind_iss_to_str, str_to_ind_iss, None;
    None = -1 => "",
    Exigivel = 1 => "1",
    NaoIncidencia = 2 => "2",
    Isencao = 3 => "3",
    Exportacao = 4 => "4",
    Imunidade = 5 => "5",
    ExigibilidadeSuspensaDecisaoJudicial = 6 => "6",
    ExigibilidadeSuspensaProcessoAdministrativo = 7 => "7",
}

codigos! {
    IndIncentivo, ind_incentivo_to_str, str_to_ind_incentivo, None;
    None = -1 => "",
    Sim = 1 => "1",
    Nao = 2 => "2",
}

codigos! {
    CRegTrib, c_reg_trib_to_str, str_to_c_reg_trib, None;
    None = -1 => "",
    MicroempresaMunicipal = 1 => "1",
    Estimativa = 2 => "2",
    SociedadeProfissionais = 3 => "3",
    Cooperativa = 4 => "4",
    MEI = 5 => "5",
    MEPP = 6 => "6",
}

codigos! {
    ModFrete, mod_frete_to_str, str_to_mod_frete, None;
    None = -1 => "",
    PorContaRemetente = 0 => "0",
    PorContaDestinatario = 1 => "1",
    PorContaTerceiros = 2 => "2",
    ProprioContaRemetente = 3 => "3",
    ProprioContaDestinatario = 4 => "4",
    SemFrete = 9 => "9",
}

// O leiaute YA01b usa 0 para pagamento à vista e 1 para pagamento a prazo.
codigos! {
    IndPag, ind_pag_to_str, str_to_ind_pag, None;
    None = -1 => "",
    PagamentoAVista = 0 => "0",
    PagamentoAPrazo = 1 => "1",
}

codigos! {
    TPag, t_pag_to_str, str_to_t_pag, None;
    None = -1 => "",
    Dinheiro = 1 => "01",
    Cheque = 2 => "02",
    CartaoCredito = 3 => "03",
    CartaoDebito = 4 => "04",
    Crediario = 5 => "05",
    ValeAlimentacao = 10 => "10",
    ValeRefeicao = 11 => "11",
    ValePresente = 12 => "12",
    ValeCombustivel = 13 => "13",
    DuplicataMercanti = 14 => "14",
    BoletoBancario = 15 => "15",
    DepositoBancario = 16 => "16",
    PixDinamico = 17 => "17",
    TranferenciaBancaria = 18 => "18",
    ProgramaFidelidade = 19 => "19",
    SemPagamento = 90 => "90",
    PagamentoPosterior = 91 => "91",
    Outros = 99 => "99",
    PixEstatico = 20 => "20",
    CreditoEmLoja = 21 => "21",
    PagamentoEletronicoNaoInformado = 22 => "22",
    PixAutomatico = 23 => "23",
    TefBookTransfer = 24 => "24",
}

impl TPag {
    pub const CREDITO_LOJA: Self = Self::Crediario;
    pub const PIX: Self = Self::PixDinamico;
}

codigos! {
    TpIntegra, tp_integra_to_str, str_to_tp_integra, None;
    None = -1 => "",
    PagamentoIntegrado = 1 => "1",
    PagamentoNaoIntegrado = 2 => "2",
}

codigos! {
    TBand, t_band_to_str, str_to_t_band, None;
    None = -1 => "",
    Visa = 1 => "01",
    Mastercard = 2 => "02",
    AmericanExpress = 3 => "03",
    Sorocred = 4 => "04",
    DinersClub = 5 => "05",
    Elo = 6 => "06",
    Hipercard = 7 => "07",
    Aura = 8 => "08",
    Cabal = 9 => "09",
    Alelo = 10 => "10",
    BanesCard = 11 => "11",
    CalCard = 12 => "12",
    Credz = 13 => "13",
    Discover = 14 => "14",
    GoodCard = 15 => "15",
    GreenCard = 16 => "16",
    Hiper = 17 => "17",
    JcB = 18 => "18",
    Mais = 19 => "19",
    MaxVan = 20 => "20",
    Policard = 21 => "21",
    RedeCompras = 22 => "22",
    Sodexo = 23 => "23",
    ValeCard = 24 => "24",
    Verocheque = 25 => "25",
    VR = 26 => "26",
    Ticket = 27 => "27",
    Outros = 99 => "99",
}

codigos! {
    IndDeduzDeson, ind_deduz_deson_to_str, str_to_ind_deduz_deson, None;
    None = -1 => "",
    Nao = 0 => "0",
    Sim = 1 => "1",
}

codigos! {
    IndProc, ind_proc_to_str, str_to_ind_proc, None;
    None = -1 => "",
    SEFAZ = 0 => "0",
    JusticaFederal = 1 => "1",
    JusticaEstadual = 2 => "2",
    SecexRFB = 3 => "3",
    CONFAZ = 4 => "4",
    Outros = 9 => "9",
}

codigos! {
    TpAto, tp_ato_to_str, str_to_tp_ato, None;
    None = -1 => "",
    TermoAcordo = 8 => "08" | "8",
    RegimeEspecial = 10 => "10",
    AutorizacaoEspecifica = 12 => "12",
    AjusteSINIEF = 14 => "14",
    ConvenioICMS = 15 => "15",
}

codigos! {
    TpEvento, tp_evento_to_str, str_to_tp_evento, None;
    None = -1 => "",
    CartaCorrecao = 110110 => "110110",
    Cancelamento = 110111 => "110111",
    CancelamentoSubstituicao = 110112 => "110112",
    ComprovanteEntregaNFe = 110130 => "110130",
    CancelComprovanteEntregaNFe = 110131 => "110131",
    EPEC = 110140 => "110140",
    InsucessoEntregaNFe = 110192 => "110192",
    CancelInsucessoEntregaNFe = 110193 => "110193",
    ECONF = 110750 => "110750",
    CancelECONF = 110751 => "110751",
    PedidoProrrogacao1 = 111500 => "111500",
    PedidoProrrogacao2 = 111501 => "111501",
    CancelPedidoProrrogacao1 = 111502 => "111502",
    CancelPedidoProrrogacao2 = 111503 => "111503",
    FiscoPedidoProrrogacao1 = 411500 => "411500",
    FiscoPedidoProrrogacao2 = 411501 => "411501",
    FiscoCancelPedidoProrrogacao1 = 411502 => "411502",
    FiscoCancelPedidoProrrogacao2 = 411503 => "411503",
    AtorInteressadoNFeTransp = 110150 => "110150",
    ConfirmacaoOperacaoDest = 210200 => "210200",
    CienciaOperacaoDest = 210210 => "210210",
    DesconhecimentoOperacaoDest = 210220 => "210220",
    OperacaoNaoRealizadaDest = 210240 => "210240",
    CancelamentoEvento = 110001 => "110001",
    VinculacaoPagamento = 110300 => "110300",
    PagamentoIntegral = 112110 => "112110",
    ImportacaoSemIsencao = 112120 => "112120",
    PerecimentoFornecedor = 112130 => "112130",
    FornecimentoNaoRealizado = 112140 => "112140",
    AtualizacaoPrevisaoEntrega = 112150 => "112150",
    ApropriacaoCreditoPresumido = 211110 => "211110",
    PerecimentoAdquirente = 211124 => "211124",
    AceiteDebito = 211128 => "211128",
    ImobilizacaoItem = 211130 => "211130",
    CreditoCombustivel = 211140 => "211140",
    CreditoAtividadeAdquirente = 211150 => "211150",
    ManifestacaoTransferenciaIBS = 212110 => "212110",
    ManifestacaoTransferenciaCBS = 212120 => "212120",
    DeclaracaoBemNaoInternalizado = 112124 => "112124",
    InformacaoPagamentoAntecipado = 112160 => "112160",
    EstornoCreditoPresumidoNota = 211114 => "211114",
    EstornoCreditoPresumidoEvento = 211118 => "211118",
    CreditoCBSDevolucao = 211122 => "211122",
    AceiteCredito = 211134 => "211134",
    EstornoCreditoCombustivel = 211144 => "211144",
    EstornoCreditoAtividadeSolicitacao = 211154 => "211154",
    EstornoCreditoAtividadeAutomatico = 211158 => "211158",
    DeclaracaoIBSAreaIncentivada = 211170 => "211170",
    ParticipacaoConsorcio = 211180 => "211180",
    EstornoCreditoGenerico = 211190 => "211190",
    TributacaoSimplesNacional = 412140 => "412140",
    ApresentacaoDesembaraco = 412150 => "412150",
    ConclusaoDesembaraco = 412154 => "412154",
    FiscoManifestacaoTransferenciaIBS = 412120 => "412120",
    FiscoManifestacaoTransferenciaCBS = 412130 => "412130",
    AlertaSimulacaoOperacaoEmitente = 400100 => "400100",
    CancelAlertaSimulacaoOperacaoEmitente = 400101 => "400101",
    AlertaSimulacaoOperacaoEmitenteInex = 400104 => "400104",
    CancelAlertaSimulacaoOperacaoEmitenteInex = 400105 => "400105",
    AlertaMercadoriaSemOrigem = 400120 => "400120",
    CancelAlertaMercadoriaSemOrigem = 400121 => "400121",
    DocumentoFiscalInidoneo = 400200 => "400200",
    CancelDocumentoFiscalInidoneo = 400201 => "400201",
    VistoEletronicoFisco = 400300 => "400300",
    CancelVistoEletronicoFisco = 400301 => "400301",
    AlertaSimulacaoOperacaoDest = 500100 => "500100",
    CancelAlertaSimulacaoOperacaoDest = 500101 => "500101",
    AlertaSimulacaoOperacaoDestInex = 500104 => "500104",
    CancelAlertaSimulacaoOperacaoDestInex = 500105 => "500105",
    NFeReferenciada = 410300 => "410300",
    RegistroPassagemNFe = 610500 => "610500",
    CancelRegistroPassagemNFe = 610501 => "610501",
    RegistroPassagemMDFe = 610510 => "610510",
    CancelRegistroPassagemMDFe = 610511 => "610511",
    RegistroPassagemMDFeCTe = 610514 => "610514",
    CancelRegistroPassagemMDFeCTe = 610515 => "610515",
    RegistroPassagemNFeBRId = 610550 => "610550",
    RegistroPassagemAutomaticoMDFe = 610552 => "610552",
    RegistroPassagemAutomaticoMDFeCTe = 610554 => "610554",
    ComprovanteEntregaCTe = 610130 => "610130",
    CancelComprovanteEntregaCTe = 610131 => "610131",
    CTeAutorizado = 610600 => "610600",
    CTeCancelado = 610601 => "610601",
    MDFeAutorizado = 610610 => "610610",
    MDFeCancelado = 610611 => "610611",
    MDFeAutorizadoCTe = 610614 => "610614",
    CancelMDFeAutorizadoCTe = 610615 => "610615",
    AverbacaoExportacao = 790700 => "790700",
    VistoriaSUFRAMA = 990900 => "990900",
    InternalizacaoSUFRAMA = 990910 => "990910",
}

codigos! {
    TpAutor, tp_autor_to_str, str_to_tp_autor, None;
    None = -1 => "",
    EmpresaEmitente = 1 => "1",
    EmpresaDestinataria = 2 => "2",
    EmpresaTerceiros = 3 => "3",
    Fisco = 5 => "5",
    RFB = 6 => "6",
    EmpresaSucessora = 8 => "8",
    OutrosOrgaos = 9 => "9",
}

codigos! {
    TpAutorizacao, tp_autorizacao_to_str, str_to_tp_autorizacao, None;
    None = -1 => "",
    NaoPermite = 0 => "0",
    PermiteTranspAutTransp = 1 => "1",
}

codigos! {
    IndImport, ind_import_to_str, str_to_ind_import, None;
    None = -1 => "",
    Nacional = 0 => "0",
    Importado = 1 => "1",
}

codigos! {
    MotRedAdRem, mot_red_ad_rem_to_str, str_to_mot_red_ad_rem, None;
    None = -1 => "",
    TransporteColetivoPassageiros = 1 => "1",
    Outros = 9 => "9",
}

codigos! {
    TpMotivo, tp_motivo_to_str, str_to_tp_motivo, None;
    None = -1 => "",
    RecebedorNaoEncontrado = 1 => "1",
    RecusaRecebedor = 2 => "2",
    EnderecoInexistente = 3 => "3",
    Outros = 4 => "4",
}

// Tipo de operação da contranota de produtor rural (`cIndOpCN`).
codigos! {
    CIndOpCN, c_ind_op_cn_to_str, str_to_c_ind_op_cn, None;
    None = -1 => "",
    ContranotaFixacao = 1 => "1",
    ContranotaSimples = 2 => "2",
    EntradaComplementar = 3 => "3",
    EntradaSemNotaProdutor = 4 => "4",
    EntradaNotaProdutorPosterior = 5 => "5",
}

// Tipo da identificação do produto (`tpIdentProd`).
codigos! {
    TpIdentProd, tp_ident_prod_to_str, str_to_tp_ident_prod, None;
    None = -1 => "",
    RENAVAM = 1 => "01",
    TiePrpm = 2 => "02",
    RAB = 3 => "03",
    IMEI = 4 => "04",
    NumeroSerie = 5 => "05",
    NumeracaoFabricante = 90 => "90",
    OutraFormaComprovacao = 91 => "91",
    SemControle = 99 => "99",
}

// Identificador de veículo automotor (`indAutomotor`).
codigos! {
    IndAutomotor, ind_automotor_to_str, str_to_ind_automotor, None;
    None = -1 => "",
    Nao = 0 => "0",
    Sim = 1 => "1",
}

// Fornecimento na situação do art. 408 da LC 214/25 (`indTransicao408`).
codigos! {
    IndTransicao408, ind_transicao408_to_str, str_to_ind_transicao408, None;
    None = -1 => "",
    Sim = 1 => "1",
}

// Tributo a estornar do DF-e referenciado na perda em estoque (`indRefPerda`).
codigos! {
    IndRefPerda, ind_ref_perda_to_str, str_to_ind_ref_perda, None;
    None = -1 => "",
    IBSCBS = 1 => "1",
    ICMS = 2 => "2",
    IBSCBSeICMS = 3 => "3",
}

// Código de atividade do Simples Nacional (`cAtivSN`).
codigos! {
    CAtivSN, c_ativ_sn_to_str, str_to_c_ativ_sn, None;
    None = -1 => "",
    RevendaIndustrializacaoAnexoI = 1 => "01",
    BensMateriaisSemICMSAnexoI = 2 => "02",
    IndustrializacaoZFMAnexoII = 3 => "03",
    BensMateriaisZFMSemICMSAnexoII = 4 => "04",
    OperacaoNaoTributavel = 90 => "90",
}

// Tipo de regime de apuração do IBS e da CBS (`tpRegimeIBSCBS`).
codigos! {
    TpRegimeIBSCBS, tp_regime_ibscbs_to_str, str_to_tp_regime_ibscbs, None;
    None = -1 => "",
    SimplesRegimeRegular = 1 => "1",
    PendenteSimplesNacional = 2 => "2",
    PendenteSimplesExcesso = 3 => "3",
    PendenteSimplesRegimeRegular = 4 => "4",
}

// Motivo do estorno de crédito do evento 211190 (`cMotivo`).
codigos! {
    CMotivoEstorno, c_motivo_estorno_to_str, str_to_c_motivo_estorno, None;
    None = -1 => "",
    ValorMaiorSemNotaReducao = 1 => "1",
    DestinatarioErrado = 2 => "2",
    Outros = 9 => "9",
}

// Tipo de receita bruta do Simples Nacional do evento 412140 (`tpRBSN`).
codigos! {
    TpRBSN, tp_rbsn_to_str, str_to_tp_rbsn, None;
    None = -1 => "",
    NaoReceitaBruta = 0 => "0",
    Interna = 1 => "1",
    InternaSemCalculo = 2 => "2",
    ExportacaoDireta = 3 => "3",
    ExportacaoIndireta = 4 => "4",
    InternaExportacao = 5 => "5",
    FornecimentoIncompativel = 9 => "9",
}

pub const fn web_services_nf_to_metodo(servico: WebServicesNF) -> &'static str {
    match servico {
        WebServicesNF::NFeAutorizacao => "NFeAutorizacao",
        WebServicesNF::NFeConsultaCadastro => "CadConsultaCadastro",
        WebServicesNF::NFeConsultaProtocolo => "NFeConsultaProtocolo",
        WebServicesNF::NFeInutilizacao => "NFeInutilizacao",
        WebServicesNF::NFeRecepcaoEvento => "NFeRecepcaoEvento",
        WebServicesNF::NFeRetAutorizacao => "NFeRetAutorizacao",
        WebServicesNF::NFeStatusServico => "NFeStatusServico",
        WebServicesNF::NFeDistribuicaoDFe => "NFeDistribuicaoDFe",
        _ => "",
    }
}

pub const fn versao_layout(servico: WebServicesNF) -> &'static str {
    match servico {
        WebServicesNF::NFeAutorizacao => "4.00",
        WebServicesNF::NFeConsultaCadastro => "2.00",
        WebServicesNF::NFeConsultaProtocolo => "4.00",
        WebServicesNF::NFeInutilizacao => "4.00",
        WebServicesNF::NFeRecepcaoEvento => "1.00",
        WebServicesNF::NFeRetAutorizacao => "4.00",
        WebServicesNF::NFeStatusServico => "4.00",
        WebServicesNF::NFeDistribuicaoDFe => "1.01",
        _ => "",
    }
}

pub const fn descricao_manifestacao(tipo: TpEvento) -> &'static str {
    match tipo {
        TpEvento::ConfirmacaoOperacaoDest => "Confirmacao da Operacao",
        TpEvento::CienciaOperacaoDest => "Ciencia da Operacao",
        TpEvento::DesconhecimentoOperacaoDest => "Desconhecimento da Operacao",
        TpEvento::OperacaoNaoRealizadaDest => "Operacao nao Realizada",
        _ => "",
    }
}

pub const fn descricao_evento_rtc(tipo: TpEvento) -> &'static str {
    match tipo {
        TpEvento::CancelamentoEvento => "Cancelamento de Evento",
        TpEvento::VinculacaoPagamento => "Vinculação Pagamento",
        TpEvento::PagamentoIntegral => {
            "Informação de efetivo pagamento integral para liberar crédito presumido do adquirente"
        }
        TpEvento::ImportacaoSemIsencao => "Importação em ALC/ZFM não convertida em isenção",
        TpEvento::PerecimentoFornecedor => {
            "Perecimento, perda, roubo ou furto durante o transporte contratado pelo fornecedor"
        }
        TpEvento::FornecimentoNaoRealizado => "Fornecimento não realizado com pagamento antecipado",
        TpEvento::AtualizacaoPrevisaoEntrega => "Atualização da Data de Previsão de Entrega",
        TpEvento::ApropriacaoCreditoPresumido => "Solicitação de Apropriação de crédito presumido",
        TpEvento::PerecimentoAdquirente => {
            "Perecimento, perda, roubo ou furto durante o transporte contratado pelo adquirente"
        }
        TpEvento::AceiteDebito => "Aceite de débito na apuração por emissão de nota de crédito",
        TpEvento::ImobilizacaoItem => "Imobilização de Item",
        TpEvento::CreditoCombustivel => "Solicitação de Apropriação de Crédito de Combustível",
        TpEvento::CreditoAtividadeAdquirente => {
            "Solicitação de Apropriação de Crédito para bens e serviços que dependem de atividade do adquirente"
        }
        TpEvento::ManifestacaoTransferenciaIBS => {
            "Manifestação sobre Pedido de Transferência de Crédito de IBS em Operação de Sucessão"
        }
        TpEvento::ManifestacaoTransferenciaCBS => {
            "Manifestação sobre Pedido de Transferência de Crédito de CBS em Operação de Sucessão"
        }
        TpEvento::DeclaracaoBemNaoInternalizado => {
            "Declaração de tributo de bem não internalizado em área incentivada"
        }
        TpEvento::InformacaoPagamentoAntecipado => "Informação de Pagamento Antecipado",
        TpEvento::EstornoCreditoPresumidoNota => {
            "Solicitação de Estorno de Crédito presumido apropriado via nota"
        }
        TpEvento::EstornoCreditoPresumidoEvento => {
            "Solicitação de Estorno de Crédito presumido apropriado via evento"
        }
        TpEvento::CreditoCBSDevolucao => {
            "Solicitação de Apropriação de Crédito de CBS relativo a bens recebidos em devolução de vendas anteriores a janeiro/2027"
        }
        TpEvento::AceiteCredito => "Aceite de crédito na apuração por emissão de nota de débito",
        TpEvento::EstornoCreditoCombustivel => {
            "Solicitação de Estorno de Apropriação de Crédito de Combustível"
        }
        TpEvento::EstornoCreditoAtividadeSolicitacao => {
            "Solicitação de Estorno de Crédito para bens e serviços que dependem de atividade do adquirente (apropriado por solicitação)"
        }
        TpEvento::EstornoCreditoAtividadeAutomatico => {
            "Solicitação de Estorno de Crédito para bens e serviços que dependem de atividade do adquirente (apropriado automaticamente)"
        }
        TpEvento::DeclaracaoIBSAreaIncentivada => {
            "Declaração de IBS incidente sobre entrada de bem em área incentivada"
        }
        TpEvento::ParticipacaoConsorcio => "Percentuais de participação na aquisição de consórcio",
        TpEvento::EstornoCreditoGenerico => "Solicitação de Estorno de Crédito (Genérico)",
        _ => "",
    }
}

pub const fn descricao_evento_entrega(tipo: TpEvento) -> &'static str {
    match tipo {
        TpEvento::ComprovanteEntregaNFe => "Comprovante de Entrega da NF-e",
        TpEvento::CancelComprovanteEntregaNFe => "Cancelamento Comprovante de Entrega da NF-e",
        TpEvento::InsucessoEntregaNFe => "Insucesso na Entrega da NF-e",
        TpEvento::CancelInsucessoEntregaNFe => "Cancelamento Insucesso na Entrega da NF-e",
        _ => "",
    }
}

pub const fn orgao_evento_entrega(tipo: TpEvento) -> i32 {
    match tipo {
        TpEvento::ComprovanteEntregaNFe | TpEvento::CancelComprovanteEntregaNFe => 91,
        TpEvento::InsucessoEntregaNFe | TpEvento::CancelInsucessoEntregaNFe => 92,
        _ => 0,
    }
}

/// Indica se o evento deve usar o autorizador da nota.
///
/// Em um cancelamento, `tipo_evento_aut` identifica o evento autorizado que será cancelado.
pub const fn usa_autorizador_da_nota(tipo: TpEvento, tipo_evento_aut: TpEvento) -> bool {
    matches!(tipo, TpEvento::VinculacaoPagamento)
        || (matches!(tipo, TpEvento::CancelamentoEvento)
            && matches!(tipo_evento_aut, TpEvento::VinculacaoPagamento))
}

/// Eventos da RTC gerados somente pelo Fisco: a biblioteca lê, mas não gera nem envia.
pub const fn evento_rtc_fisco(tipo: TpEvento) -> bool {
    matches!(
        tipo,
        TpEvento::TributacaoSimplesNacional
            | TpEvento::ApresentacaoDesembaraco
            | TpEvento::ConclusaoDesembaraco
    )
}

/// Eventos do Fisco e propagados pelo Ambiente Nacional, só identificados na leitura.
pub const fn evento_somente_leitura(tipo: TpEvento) -> bool {
    matches!(
        tipo,
        TpEvento::FiscoManifestacaoTransferenciaIBS
            | TpEvento::FiscoManifestacaoTransferenciaCBS
            | TpEvento::NFeReferenciada
    ) || matches!(
        tipo as i32,
        400100..=400301 | 500100..=500105 | 610130..=610615 | 790700 | 990900 | 990910
    )
}

/// A chave é de NF-e fora da faixa de série 890-919, única situação em que o emitente pode
/// ser contribuinte exclusivo do IBS/CBS (NT 2026.007).
pub fn chave_admite_contrib_exclusivo_ibscbs(chave: &str) -> bool {
    if chave.len() != 44 || chave.get(20..22) != Some("55") {
        return false;
    }
    let serie = chave.get(22..25).and_then(|s| s.parse().ok()).unwrap_or(0);
    !(890..=919).contains(&serie)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ind_pag_usa_os_codigos_do_leiaute() {
        assert_eq!(str_to_ind_pag("0"), IndPag::PagamentoAVista);
        assert_eq!(str_to_ind_pag("1"), IndPag::PagamentoAPrazo);
        assert_eq!(str_to_ind_pag("2"), IndPag::None);
        assert_eq!(ind_pag_to_str(IndPag::PagamentoAVista), "0");
        assert_eq!(ind_pag_to_str(IndPag::PagamentoAPrazo), "1");
    }

    #[test]
    fn conversoes_preservam_zeros_e_aliases_do_layout() {
        assert_eq!(cst_icms_to_str(CstICMS::ICMS02), "02");
        assert_eq!(str_to_cst_icms("02"), CstICMS::ICMS02);
        assert_eq!(str_to_cst_icms("Part10"), CstICMS::ICMSPart10);
        assert_eq!(tp_ato_to_str(str_to_tp_ato("8")), "08");
        assert_eq!(
            versao_qr_code_nf_to_str(str_to_versao_qr_code_nf("3")),
            "3.00"
        );
    }
}
