// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

//! Gera uma NF-e com dados fictícios e, conforme a configuração, a assina, valida e envia.
//!
//! A configuração vem de variáveis de ambiente, todas opcionais:
//!
//! - `RUSTNFE_SCHEMAS_DIR`: pasta dos schemas XSD, para validar a nota;
//! - `RUSTNFE_CERT_PFX` e `CPPBR_CERT_SENHA`: certificado PFX e senha, para assinar.
//!
//! O envio só acontece com o argumento `--enviar`, sempre em homologação.

use std::env;

use chrono::{Local, SecondsFormat};
use rust_nfe::base::container::Container;
use rust_nfe::base::convdf::{ModeloDF, TpAmb, UF, uf_to_int};
use rust_nfe::convnf::{
    Crt, CstCOFINS, CstICMS, CstPIS, FinNFe, IdDest, IndFinal, IndIEDest, IndPres, IndSinc, IndTot,
    ModBC, ModFrete, Orig, ProcEmi, TPag, TpEmis, TpImp, TpNF,
};
use rust_nfe::grupos::{Dest, Det, Emit, Ide};
use rust_nfe::{ConfigNFe, InfNFe, RustNfe};

struct Item {
    codigo: &'static str,
    descricao: &'static str,
    ncm: &'static str,
    quantidade: f64,
    valor_unitario: f64,
}

const ITENS: [Item; 2] = [
    Item {
        codigo: "001",
        descricao: "CADERNO UNIVERSITARIO 100 FOLHAS",
        ncm: "48202000",
        quantidade: 2.0,
        valor_unitario: 15.5,
    },
    Item {
        codigo: "002",
        descricao: "CANETA ESFEROGRAFICA AZUL",
        ncm: "96081000",
        quantidade: 10.0,
        valor_unitario: 1.9,
    },
];

const MUNICIPIO: i32 = 1_100_205;
const ALIQUOTA_ICMS: f64 = 18.0;
// Alíquotas de teste de 2026 (NT 2025.002).
const ALIQUOTA_IBS_UF: f64 = 0.1;
const ALIQUOTA_CBS: f64 = 0.9;

fn percentual(base: f64, aliquota: f64) -> f64 {
    (base * aliquota).round() / 100.0
}

fn configurar(config: &mut ConfigNFe) {
    config.set_modelo(ModeloDF::NFe);
    config.set_tipo_emissao(TpEmis::Normal);
    config.set_indicador_sincrono(IndSinc::Sim);
    config.webservices.set_uf(UF::RO);
    config.webservices.set_tpamb(TpAmb::Homologacao);
    if let Ok(pasta) = env::var("RUSTNFE_SCHEMAS_DIR") {
        config.arquivos.set_caminho_schema(pasta);
    }
}

fn preencher_ide(ide: &mut Ide, config: &ConfigNFe) {
    ide.set_cuf(uf_to_int(config.webservices.uf()));
    // O emitente deve sortear o cNF; aqui ele é fixo para o exemplo ser reproduzível.
    ide.set_cnf(48_151_623);
    ide.set_natop("VENDA DE MERCADORIA");
    ide.set_mod(config.modelo());
    ide.set_serie(1);
    ide.set_nnf(1);
    ide.set_dhemi(Some(
        Local::now().to_rfc3339_opts(SecondsFormat::Secs, false),
    ));
    ide.set_tpnf(TpNF::Saida);
    ide.set_iddest(IdDest::Interna);
    ide.set_cmunfg(MUNICIPIO);
    ide.set_tpimp(TpImp::Retrato);
    ide.set_tpemis(config.tipo_emissao());
    ide.set_tpamb(config.webservices.tpamb());
    ide.set_finnfe(FinNFe::Normal);
    ide.set_indfinal(IndFinal::ConsumidorFinal);
    ide.set_indpres(IndPres::Presencial);
    ide.set_procemi(ProcEmi::AplicativoContribuinte);
    ide.set_verproc("RustNFe");
}

fn preencher_emitente(emit: &mut Emit) {
    emit.set_cnpj("12345678000195");
    emit.set_xnome("EMPRESA FICTICIA LTDA");
    emit.set_ie("12345678901234");
    emit.set_crt(Crt::RegimeNormal);
    let endereco = &mut emit.enderemit;
    endereco.set_xlgr("RUA A");
    endereco.set_nro(100);
    endereco.set_xbairro("CENTRO");
    endereco.set_cmun(MUNICIPIO);
    endereco.set_xmun("PORTO VELHO");
    endereco.set_uf("RO");
    endereco.set_cep(76_801_000);
    endereco.set_cpais(1058);
    endereco.set_xpais("BRASIL");
}

fn preencher_destinatario(dest: &mut Dest) {
    dest.set_cpf("12345678909");
    // Texto exigido pela SEFAZ em homologação.
    dest.set_xnome("NF-E EMITIDA EM AMBIENTE DE HOMOLOGACAO - SEM VALOR FISCAL");
    dest.set_indiedest(IndIEDest::NaoContribuinte);
    let endereco = &mut dest.enderdest;
    endereco.set_xlgr("RUA B");
    endereco.set_nro(200);
    endereco.set_xbairro("CENTRO");
    endereco.set_cmun(MUNICIPIO);
    endereco.set_xmun("PORTO VELHO");
    endereco.set_uf("RO");
    endereco.set_cep(76_801_000);
    endereco.set_cpais(1058);
    endereco.set_xpais("BRASIL");
}

/// Preenche o rascunho (`obj`) da lista e o confirma com `add()`.
fn adicionar_item(itens: &mut Container<Det>, item: &Item) {
    let numero = itens.count() as i32 + 1;
    let valor = item.quantidade * item.valor_unitario;
    let det = &mut itens.obj;

    let prod = &mut det.prod;
    prod.set_nitem(numero);
    prod.set_cprod(item.codigo);
    prod.set_cean("SEM GTIN");
    prod.set_xprod(item.descricao);
    prod.set_ncm(item.ncm);
    prod.set_cfop("5102");
    prod.set_ucom("UN");
    prod.set_qcom(item.quantidade);
    prod.set_vuncom(item.valor_unitario);
    prod.set_vprod(valor);
    prod.set_ceantrib("SEM GTIN");
    prod.set_utrib("UN");
    prod.set_qtrib(item.quantidade);
    prod.set_vuntrib(item.valor_unitario);
    prod.set_indtot(IndTot::CompoeTotalNF);

    let imposto = &mut det.imposto;
    let valor_icms = percentual(valor, ALIQUOTA_ICMS);
    imposto.icms.set_orig(Orig::Nacional);
    imposto.icms.set_cst(CstICMS::ICMS00);
    imposto.icms.set_modbc(ModBC::ValorOperacao);
    imposto.icms.set_vbc(valor);
    imposto.icms.set_picms(ALIQUOTA_ICMS);
    imposto.icms.set_vicms(valor_icms);
    imposto.pis.set_cst(CstPIS::PIS49);
    imposto.cofins.set_cst(CstCOFINS::COFINS49);

    // Tributação integral. A base exclui o ICMS.
    let base = valor - valor_icms;
    let ibs = percentual(base, ALIQUOTA_IBS_UF);
    imposto.ibscbs.set_cst("000");
    imposto.ibscbs.set_cclasstrib("000001");
    let grupo = &mut imposto.ibscbs.gibscbs;
    grupo.set_vbc(base);
    grupo.gibsuf.set_pibsuf(ALIQUOTA_IBS_UF);
    grupo.gibsuf.set_vibsuf(ibs);
    grupo.set_vibs(ibs);
    grupo.gcbs.set_pcbs(ALIQUOTA_CBS);
    grupo.gcbs.set_vcbs(percentual(base, ALIQUOTA_CBS));

    itens.add();
}

fn preencher_totais(inf: &mut InfNFe) {
    let somar = |valor: fn(&Det) -> f64| inf.det.iter().map(valor).sum::<f64>();
    let produtos = somar(|det| det.prod.vprod());
    let base_icms = somar(|det| det.imposto.icms.vbc());
    let icms = somar(|det| det.imposto.icms.vicms());
    let base_ibscbs = somar(|det| det.imposto.ibscbs.gibscbs.vbc());
    let ibs = somar(|det| det.imposto.ibscbs.gibscbs.vibs());
    let cbs = somar(|det| det.imposto.ibscbs.gibscbs.gcbs.vcbs());

    let total = &mut inf.total.icmstot;
    total.set_vbc(base_icms);
    total.set_vicms(icms);
    total.set_vprod(produtos);
    total.set_vnf(produtos);

    // Em 2026, o IBS e a CBS não compõem o vNF.
    let total = &mut inf.total.ibscbstot;
    total.set_vbcibscbs(base_ibscbs);
    total.gibs.gibsuf.set_vibsuf(ibs);
    total.gibs.set_vibs(ibs);
    total.gcbs.set_vcbs(cbs);

    inf.transp.set_modfrete(ModFrete::SemFrete);
    inf.pag.detpag.obj.set_tpag(TPag::Dinheiro);
    inf.pag.detpag.obj.set_vpag(produtos);
    inf.pag.detpag.add();
}

fn preencher_nota(nfe: &mut RustNfe) {
    let inf = &mut nfe.nota_fiscal.nfe.obj.infnfe;
    inf.set_versao("4.00");
    preencher_ide(&mut inf.ide, &nfe.config);
    preencher_emitente(&mut inf.emit);
    preencher_destinatario(&mut inf.dest);
    for item in &ITENS {
        adicionar_item(&mut inf.det, item);
    }
    preencher_totais(inf);
    inf.infadic
        .set_infcpl("Nota gerada pelo exemplo do RustNFe.");
    nfe.nota_fiscal.nfe.add();
}

fn main() -> Result<(), String> {
    let mut nfe = RustNfe::new();
    configurar(&mut nfe.config);
    preencher_nota(&mut nfe);

    let RustNfe {
        config,
        nota_fiscal,
        ..
    } = &mut nfe;
    if !nota_fiscal.gerar(config) {
        return Err(format!("Erro ao gerar: {}", nota_fiscal.erro()));
    }
    println!("Chave: {}", nota_fiscal.nfe[0].chnfe());

    let (Ok(pfx), Ok(senha)) = (env::var("RUSTNFE_CERT_PFX"), env::var("CPPBR_CERT_SENHA")) else {
        println!("{}", nota_fiscal.nfe[0].xml_original());
        println!("Informe o certificado para assinar a nota.");
        return Ok(());
    };
    config.certificado.set_caminho(pfx);
    config.certificado.set_senha(senha);
    if !config.certificado.carregar() {
        return Err(format!(
            "Erro no certificado: {}",
            config.certificado.erro()
        ));
    }
    if !nota_fiscal.assinar(config) {
        return Err(format!("Erro ao assinar: {}", nota_fiscal.erro()));
    }
    println!("{}", nota_fiscal.nfe[0].xml_assinado());

    if config.arquivos.caminho_schema().is_empty() {
        println!("Informe a pasta dos schemas para validar a nota.");
        return Ok(());
    }
    if !nota_fiscal.validar(config) {
        return Err(format!("Nota inválida: {}", nota_fiscal.erro()));
    }
    println!("Nota válida pelos schemas.");

    if env::args().any(|argumento| argumento == "--enviar") {
        if !nota_fiscal.enviar(config, 1) {
            return Err(format!("Erro no envio: {}", nota_fiscal.erro()));
        }
        let lote = &nota_fiscal.retorno;
        println!("Lote: {} {}", lote.cstat(), lote.xmotivo());
        let protocolo = &nota_fiscal.nfe[0].protnfe;
        println!("Nota: {} {}", protocolo.cstat(), protocolo.xmotivo());
    }
    Ok(())
}
