// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use std::{collections::HashMap, fs, path::Path};

use serde_json::Value;

use super::InfNFe;
use super::grupos::{GDif, GRed};
use crate::base::convdf::{ModeloDF, modelo_df_to_str};
use crate::base::utilitario::{para_int, quase_zero};
use crate::convnf::{Crt, FinNFe, IndBemMovelUsado, TpNFCredito, TpNFDebito, TpRegimeIBSCBS};

#[derive(Debug, Clone, Default)]
struct Cst {
    gibscbs: bool,
    gibscbsmono: bool,
    gred: bool,
    gdif: bool,
    gtransfcred: bool,
    gcredpresibszfm: bool,
    gajustecompet: bool,
}

#[derive(Debug, Clone, Default)]
struct ClassTrib {
    cst: String,
    predibs: f64,
    predcbs: f64,
    gtribregular: bool,
    gcredpresoper: bool,
    gestornocred: bool,
    gmonopadrao: bool,
    gmonoreten: bool,
    gmonoret: bool,
    indnfe: bool,
    indnfce: bool,
}

/// Tabela de CST e cClassTrib do IBS e da CBS (Informe Técnico 2025.002).
///
/// A tabela muda com frequência e não acompanha a biblioteca. O arquivo lido é o JSON exportado,
/// sem filtros, em <https://dfe-portal.svrs.rs.gov.br/DFE/ClassificacaoTributaria> (botão JSON).
/// Com a tabela carregada, a geração do XML recusa a nota com grupos do IBSCBS exigidos ou vedados
/// pelos indicadores da tabela (NT 2025.002). Sem a tabela, nada é verificado.
#[derive(Debug, Clone, Default)]
pub struct TabelaClassTrib {
    cst: HashMap<String, Cst>,
    class_trib: HashMap<String, ClassTrib>,
    erro: String,
}

// O portal exporta os indicadores como "Sim"/"Não" e os percentuais como texto com vírgula.
fn indicador(linha: &Value, coluna: &str) -> Option<bool> {
    match linha[coluna].as_str()?.trim() {
        "Sim" => Some(true),
        "Não" => Some(false),
        _ => None,
    }
}

fn percentual(linha: &Value, coluna: &str) -> Option<f64> {
    let campo = &linha[coluna];
    let valor = match campo.as_f64() {
        Some(valor) => valor,
        None => campo.as_str()?.trim().replace(',', ".").parse().ok()?,
    };
    (0.0..=100.0).contains(&valor).then_some(valor)
}

fn ler_linha(linha: &Value) -> Option<(String, String, Cst, ClassTrib)> {
    let sim = |coluna| indicador(linha, coluna);
    let cst = linha["Código da Situação Tributária"].as_str()?.to_string();
    let class_trib = linha["Código da Classificação Tributária"]
        .as_str()?
        .to_string();
    if cst.len() != 3 || class_trib.len() != 6 {
        return None;
    }
    let indicadores = Cst {
        gibscbs: sim("Exige Tributação")?,
        gibscbsmono: sim("Monofásica")?,
        gred: sim("Redução de Alíquota")?,
        gdif: sim("Diferimento")?,
        gtransfcred: sim("Transferência de Crédito")?,
        gcredpresibszfm: sim("Crédito Presumido IBS Zona Franca de Manaus")?,
        gajustecompet: sim("Ajuste de Competência")?,
    };
    let classe = ClassTrib {
        cst: cst.clone(),
        predibs: percentual(linha, "Percentual Redução IBS")?,
        predcbs: percentual(linha, "Percentual Redução CBS")?,
        gtribregular: sim("Tributação Regular")?,
        gcredpresoper: sim("Crédito Presumido")?,
        gestornocred: sim("Estorno de Crédito")?,
        gmonopadrao: sim("Tributação Monofásica Normal")?,
        gmonoreten: sim("Tributação Monofásica sujeita a retenção")?,
        gmonoret: sim("Tributação Monofásica retida anteriormente")?,
        indnfe: sim("NFe")?,
        indnfce: sim("NFCe")?,
    };
    Some((cst, class_trib, indicadores, classe))
}

struct Erros {
    nitem: i32,
    lista: Vec<String>,
}

impl Erros {
    fn exigir(&mut self, exigido: bool, informado: bool, grupo: &str, regra: &str) {
        if exigido && !informado {
            self.add(&format!("grupo {grupo} não informado"), regra);
        }
    }

    fn vedar(&mut self, vedado: bool, informado: bool, grupo: &str, regra: &str) {
        if vedado && informado {
            self.add(&format!("grupo {grupo} informado indevidamente"), regra);
        }
    }

    fn add(&mut self, texto: &str, regra: &str) {
        self.lista
            .push(format!("Item {}: {texto} ({regra}).", self.nitem));
    }

    // Códigos das regras de gMonoPadrao, gMonoReten e gMonoRet: final 10 exige e final 20 veda.
    fn mono(&mut self, grupo: &str, vazio: bool, informados: [bool; 3], regra: i32, t: &ClassTrib) {
        if vazio {
            return;
        }
        let exigidos = [t.gmonopadrao, t.gmonoreten, t.gmonoret];
        for (i, subgrupo) in ["gMonoPadrao", "gMonoReten", "gMonoRet"].iter().enumerate() {
            let caminho = format!("{grupo}/{subgrupo}");
            let numero = regra + i as i32;
            self.exigir(
                exigidos[i],
                informados[i],
                &caminho,
                &format!("UB{numero}-10"),
            );
            self.vedar(
                !exigidos[i],
                informados[i],
                &caminho,
                &format!("UB{numero}-20"),
            );
        }
    }
}

/// Dados de um tributo do gIBSCBS e as regras que o validam, na ordem: diferimento vedado e
/// exigido, redução vedada e exigida e percentual da redução.
struct Aliquota<'a> {
    grupo: &'a str,
    gdif: &'a GDif,
    gred: &'a GRed,
    aliquota: f64,
    pred_tabela: f64,
    regras: [&'a str; 5],
}

impl TabelaClassTrib {
    /// Carrega o JSON do portal. Em caso de erro, mantém a tabela anterior.
    pub fn carregar(&mut self, caminho: impl AsRef<Path>) -> bool {
        match fs::read_to_string(caminho) {
            Ok(json) => self.carregar_json(&json),
            Err(erro) => {
                self.erro = format!("Erro ao abrir a tabela cClassTrib: {erro}");
                false
            }
        }
    }

    /// O mesmo que [`Self::carregar`], com o conteúdo do arquivo.
    pub fn carregar_json(&mut self, json: &str) -> bool {
        self.erro.clear();
        let json = serde_json::from_str::<Value>(json.trim_start_matches('\u{feff}'));
        let linhas = match &json {
            Ok(Value::Array(linhas)) if !linhas.is_empty() => linhas,
            _ => {
                self.erro =
                    "A tabela cClassTrib não é o JSON exportado pelo portal da SVRS.".into();
                return false;
            }
        };

        let mut csts = HashMap::new();
        let mut classes = HashMap::new();
        for (i, linha) in linhas.iter().enumerate() {
            match ler_linha(linha) {
                Some((cst, codigo, indicadores, classe)) if !classes.contains_key(&codigo) => {
                    csts.insert(cst, indicadores);
                    classes.insert(codigo, classe);
                }
                _ => {
                    self.erro = format!(
                        "Tabela cClassTrib inválida no registro {} (cClassTrib \"{}\"): coluna \
                         ausente, valor inesperado ou código repetido.",
                        i + 1,
                        linha["Código da Classificação Tributária"]
                            .as_str()
                            .unwrap_or_default()
                    );
                    return false;
                }
            }
        }
        self.cst = csts;
        self.class_trib = classes;
        true
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.class_trib.is_empty()
    }

    pub fn erro(&self) -> &str {
        &self.erro
    }

    /// O CST exige o grupo gRed (`ind_gRed = 1`).
    pub fn exige_reducao(&self, cst: &str) -> bool {
        self.cst.get(cst).is_some_and(|cst| cst.gred)
    }

    /// Divergências entre a nota e a tabela, uma por linha. Vazio quando não há nenhuma.
    ///
    /// Ficam de fora, por falta de coluna no arquivo do portal, a vigência do cClassTrib e o
    /// `ind_gpBioDiferenca` (UB89, UB94, UB99 e UB104). A UB13-40 (gIBSCBSMono não informado)
    /// consta na NT 2025.002 v1.61 como implementação futura.
    pub fn validar(&self, infnfe: &InfNFe) -> String {
        if self.is_empty() {
            return String::new();
        }
        let mut lista = Vec::new();
        for det in &infnfe.det {
            let ibscbs = &det.imposto.ibscbs;
            if ibscbs.cst().is_empty() {
                continue;
            }
            let mut erros = Erros {
                nitem: det.prod.nitem(),
                lista: Vec::new(),
            };
            self.validar_item(infnfe, det, &mut erros);
            lista.append(&mut erros.lista);
        }
        lista.join("\n")
    }

    fn validar_item(&self, infnfe: &InfNFe, det: &super::grupos::Det, erros: &mut Erros) {
        let ide = &infnfe.ide;
        let emit = &infnfe.emit;
        let nfce = ide.r#mod() == ModeloDF::NFCe;
        let compra_gov = !ide.gcompragov.is_empty();
        let perda_estoque = ide.tpnfdebito() == TpNFDebito::PerdaEstoque;
        let dispensa_gibscbs = ide.finnfe() == FinNFe::Devolucao
            || matches!(
                ide.tpnfcredito(),
                TpNFCredito::RetornoRecusaTotalEntrega | TpNFCredito::RetornoRecusaParcialEntrega
            )
            || perda_estoque
            || ide.tpnfdebito() == TpNFDebito::RetornoRecusaParcialEntrega
            || (emit.crt() == Crt::SimplesNacional
                && emit.tpregimeibscbs() == TpRegimeIBSCBS::None);

        let ibscbs = &det.imposto.ibscbs;
        let (cst, class_trib) = (ibscbs.cst(), ibscbs.cclasstrib());
        let (c, t) = (self.cst.get(cst), self.class_trib.get(class_trib));
        if c.is_none() {
            erros.add(&format!("CST {cst} do IBS/CBS inexistente"), "UB13-10");
        }
        match t {
            None => erros.add(&format!("cClassTrib {class_trib} inexistente"), "UB14-10"),
            Some(t) if t.cst != cst => erros.add(
                &format!("cClassTrib {class_trib} incompatível com o CST {cst}"),
                "UB14-20",
            ),
            _ => {}
        }
        let (Some(c), Some(t), true) = (c, t, erros.lista.is_empty()) else {
            return;
        };
        if !(if nfce { t.indnfce } else { t.indnfe }) {
            let modelo = modelo_df_to_str(ide.r#mod());
            erros.add(
                &format!("cClassTrib {class_trib} não permitido no modelo {modelo}"),
                "UB14-25",
            );
        }

        let g = &ibscbs.gibscbs;
        let informado = !g.is_empty();
        erros.vedar(!c.gibscbs, informado, "gIBSCBS", "UB13-20");
        erros.exigir(
            c.gibscbs && !dispensa_gibscbs,
            informado,
            "gIBSCBS",
            "UB13-30",
        );
        let mono = !ibscbs.gibscbsmono.is_empty();
        erros.vedar(!c.gibscbsmono, mono, "gIBSCBSMono", "UB13-39");
        let transf = !ibscbs.gtransfcred.is_empty();
        erros.vedar(!c.gtransfcred, transf, "gTransfCred", "UB13-44");
        erros.exigir(c.gtransfcred, transf, "gTransfCred", "UB13-45");

        if c.gibscbs && informado {
            for aliquota in [
                Aliquota {
                    grupo: "gIBSUF",
                    gdif: &g.gibsuf.gdif,
                    gred: &g.gibsuf.gred,
                    aliquota: g.gibsuf.pibsuf(),
                    pred_tabela: t.predibs,
                    regras: ["UB22-10", "UB22-20", "UB26-10", "UB26-20", "UB27-10"],
                },
                Aliquota {
                    grupo: "gIBSMun",
                    gdif: &g.gibsmun.gdif,
                    gred: &g.gibsmun.gred,
                    aliquota: g.gibsmun.pibsmun(),
                    pred_tabela: t.predibs,
                    regras: ["UB40-20", "UB40-10", "UB45-10", "UB45-20", "UB46-10"],
                },
                Aliquota {
                    grupo: "gCBS",
                    gdif: &g.gcbs.gdif,
                    gred: &g.gcbs.gred,
                    aliquota: g.gcbs.pcbs(),
                    pred_tabela: t.predcbs,
                    regras: ["UB59-20", "UB59-10", "UB64-10", "UB64-20", "UB65-10"],
                },
            ] {
                validar_aliquota(erros, &aliquota, c, compra_gov, class_trib);
            }

            let reg = &g.gtribregular;
            let informado = !reg.is_empty();
            erros.exigir(t.gtribregular, informado, "gTribRegular", "UB68-10");
            erros.vedar(!t.gtribregular, informado, "gTribRegular", "UB68-11");
            if informado && !self.cst.contains_key(reg.cstreg()) {
                erros.add(&format!("CSTReg {} inexistente", reg.cstreg()), "UB69-10");
            }
            if informado && !self.class_trib.contains_key(reg.cclasstribreg()) {
                erros.add(
                    &format!("cClassTribReg {} inexistente", reg.cclasstribreg()),
                    "UB70-10",
                );
            }
        }

        if c.gibscbsmono {
            let mono = &ibscbs.gibscbsmono;
            macro_rules! mono {
                ($campo:ident, $nome:literal, $regra:literal) => {
                    let grupo = &mono.$campo;
                    erros.mono(
                        $nome,
                        grupo.is_empty(),
                        [
                            !grupo.gmonopadrao.is_empty(),
                            !grupo.gmonoreten.is_empty(),
                            !grupo.gmonoret.is_empty(),
                        ],
                        $regra,
                        t,
                    );
                };
            }
            mono!(gibsmonoadrem, "gIBSMonoAdRem", 86);
            mono!(gibsmonoadvalorem, "gIBSMonoAdValorem", 91);
            mono!(gcbsmonoadrem, "gCBSMonoAdRem", 96);
            mono!(gcbsmonoadvalorem, "gCBSMonoAdValorem", 101);
        }

        let ajuste = !ibscbs.gajustecompet.is_empty();
        erros.vedar(!c.gajustecompet, ajuste, "gAjusteCompet", "UB112-10");
        erros.exigir(
            c.gajustecompet && !nfce,
            ajuste,
            "gAjusteCompet",
            "UB112-20",
        );

        // Na perda em estoque a UB116-20 exige o estorno, mas a UB116-40 aceita a falta dele com o
        // grupo ICMS informado. Por isso a nota de perda não é recusada aqui.
        let estorno = !ibscbs.gestornocred.is_empty();
        erros.vedar(
            !t.gestornocred && !perda_estoque,
            estorno,
            "gEstornoCred",
            "UB116-10",
        );
        erros.exigir(
            t.gestornocred && !perda_estoque && !nfce,
            estorno,
            "gEstornoCred",
            "UB116-20",
        );

        if !nfce {
            let cred_pres_livre = det.prod.indbemmovelusado() == IndBemMovelUsado::BemMovelUsado
                || (!emit.isufemit().is_empty()
                    && matches!(para_int(ibscbs.gcredpresoper.ccredpres()), 7 | 10 | 11 | 13));
            erros.vedar(
                !t.gcredpresoper && !cred_pres_livre,
                !ibscbs.gcredpresoper.is_empty(),
                "gCredPresOper",
                "UB120-20",
            );
            let zfm = !ibscbs.gcredpresibszfm.is_empty();
            erros.vedar(!c.gcredpresibszfm, zfm, "gCredPresIBSZFM", "UB131-20");
            erros.exigir(c.gcredpresibszfm, zfm, "gCredPresIBSZFM", "UB131-30");
        }
    }
}

fn validar_aliquota(erros: &mut Erros, a: &Aliquota, c: &Cst, compra_gov: bool, class_trib: &str) {
    let [dif_vedado, dif_exigido, red_vedada, red_exigida, percentual] = a.regras;
    let gdif = format!("{}/gDif", a.grupo);
    let gred = format!("{}/gRed", a.grupo);
    erros.vedar(!c.gdif, !a.gdif.is_empty(), &gdif, dif_vedado);
    erros.exigir(c.gdif, !a.gdif.is_empty(), &gdif, dif_exigido);
    if !c.gred && !compra_gov {
        erros.vedar(true, !a.gred.is_empty(), &gred, red_vedada);
        return;
    }
    // Com alíquota zero, o XmlWrite gera o gRed exigido mesmo sem valores.
    let informado = !a.gred.is_empty() || quase_zero(a.aliquota);
    erros.exigir(true, informado, &gred, red_exigida);
    let esperado = if c.gred { a.pred_tabela } else { 0.0 };
    let valor = a.gred.predaliq();
    // 4 casas decimais no XML
    if informado && (valor - esperado).abs() >= 0.00005 {
        erros.add(
            &format!(
                "{gred}/pRedAliq {valor} difere do previsto para o cClassTrib {class_trib} \
                 ({esperado})"
            ),
            percentual,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linha(cst: &str, class_trib: &str, sim: &[&str], reducao: &str) -> Value {
        let mut linha = serde_json::Map::new();
        for coluna in [
            "Exige Tributação",
            "Monofásica",
            "Redução de Alíquota",
            "Diferimento",
            "Transferência de Crédito",
            "Crédito Presumido IBS Zona Franca de Manaus",
            "Ajuste de Competência",
            "Tributação Regular",
            "Crédito Presumido",
            "Estorno de Crédito",
            "Tributação Monofásica Normal",
            "Tributação Monofásica sujeita a retenção",
            "Tributação Monofásica retida anteriormente",
            "NFe",
            "NFCe",
        ] {
            let valor = if sim.contains(&coluna) { "Sim" } else { "Não" };
            linha.insert(coluna.into(), valor.into());
        }
        linha.insert("Código da Situação Tributária".into(), cst.into());
        linha.insert(
            "Código da Classificação Tributária".into(),
            class_trib.into(),
        );
        linha.insert("Percentual Redução IBS".into(), reducao.into());
        linha.insert("Percentual Redução CBS".into(), reducao.into());
        linha.into()
    }

    fn tabela() -> TabelaClassTrib {
        let json = Value::Array(vec![
            linha("000", "000001", &["Exige Tributação", "NFe"], "0"),
            linha(
                "200",
                "200001",
                &["Exige Tributação", "Redução de Alíquota", "NFe", "NFCe"],
                "60,00",
            ),
        ]);
        let mut tabela = TabelaClassTrib::default();
        assert!(tabela.carregar_json(&json.to_string()), "{}", tabela.erro());
        tabela
    }

    fn nota(cst: &str, class_trib: &str) -> InfNFe {
        let mut nota = InfNFe::default();
        let det = &mut nota.det.obj;
        det.prod.set_nitem(1);
        det.imposto.ibscbs.set_cst(cst);
        det.imposto.ibscbs.set_cclasstrib(class_trib);
        det.imposto.ibscbs.gibscbs.set_vbc(100.0);
        det.imposto.ibscbs.gibscbs.gibsuf.set_pibsuf(0.1);
        det.imposto.ibscbs.gibscbs.gcbs.set_pcbs(0.9);
        nota.det.add();
        nota
    }

    #[test]
    fn aceita_a_nota_de_acordo_com_a_tabela() {
        assert_eq!(tabela().validar(&nota("000", "000001")), "");
        assert_eq!(TabelaClassTrib::default().validar(&nota("999", "x")), "");
    }

    #[test]
    fn aponta_as_divergencias() {
        let tabela = tabela();
        assert!(tabela.validar(&nota("999", "000001")).contains("UB13-10"));
        assert!(tabela.validar(&nota("000", "200001")).contains("UB14-20"));
        let reducao = tabela.validar(&nota("200", "200001"));
        assert!(
            reducao.contains("UB26-20") && reducao.contains("UB64-20"),
            "{reducao}"
        );
        let mut nfce = nota("000", "000001");
        nfce.ide.set_mod(ModeloDF::NFCe);
        assert!(tabela.validar(&nfce).contains("UB14-25"));
    }

    #[test]
    fn mantem_a_tabela_anterior_no_erro() {
        let mut tabela = tabela();
        assert!(!tabela.carregar_json("{}"));
        assert!(!tabela.erro().is_empty());
        assert!(!tabela.carregar_json("[{\"NFe\":\"Talvez\"}]"));
        assert!(tabela.exige_reducao("200"));
        assert!(!tabela.exige_reducao("000"));
    }
}
