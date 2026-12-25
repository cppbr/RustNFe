use std::{fs, path::Path};

use crate::base::container::Container;
use crate::base::utilitario::{extrair, salvar_arquivo};

use super::wsnfe::autorizar;
use super::xmlread::XmlRead;
use super::xmlwrite::nfe_proc;
use super::{ConfigNFe, Nfe, RetConsReciNFe};

/// Gerencia as operações de nota fiscal eletrônica de uma instância de `RustNfe`.
#[derive(Debug, Clone, Default)]
pub struct NotaFiscal {
    total_erros: usize,
    erro: String,
    pub nfe: Container<Nfe>,
    pub retorno: RetConsReciNFe,
}

impl NotaFiscal {
    pub fn clear(&mut self) {
        self.total_erros = 0;
        self.erro.clear();
        self.nfe.clear();
        self.retorno.clear();
    }

    /// A nota está carregada e o emitente não tem IE, como o contribuinte exclusivo do IBS/CBS.
    pub(crate) fn emitente_sem_ie(&self, chnfe: &str) -> bool {
        !chnfe.is_empty()
            && self
                .nfe
                .iter()
                .find(|nota| nota.infnfe.id().ends_with(chnfe))
                .is_some_and(|nota| nota.infnfe.emit.ie().trim().is_empty())
    }

    /// Assina todas as notas e as grava, quando configurado.
    pub fn assinar(&mut self, config: &ConfigNFe) -> bool {
        let mut erros = 0;
        let mut gravacao = String::new();
        for nota in &mut self.nfe {
            if !nota.assinar_xml(config) {
                erros += 1;
                continue;
            }
            if config.arquivos.salvar() {
                let nome = format!("{}-nfe", nota.chnfe());
                let xml = nota.xml_assinado().as_bytes();
                if let Err(erro) = salvar_arquivo(config.caminho_nf(), &nome, ".xml", xml) {
                    gravacao = format!("Erro ao salvar o XML da nota {}: {erro}", nota.chnfe());
                }
            }
        }
        if erros == 0 && !gravacao.is_empty() {
            self.registrar_erro(gravacao);
            return false;
        }
        self.conferir("assinar", erros)
    }

    /// Gera o XML de todas as notas. O motivo de cada falha fica em `erro()` da própria nota.
    pub fn gerar(&mut self, config: &ConfigNFe) -> bool {
        let mut erros = 0;
        for nota in &mut self.nfe {
            if !nota.gerar_xml(config) {
                erros += 1;
            }
        }
        self.conferir("gerar", erros)
    }

    fn conferir(&mut self, operacao: &str, erros: usize) -> bool {
        if erros > 0 {
            self.erro = format!("Erro ao {operacao} {erros} nota(s).");
        }
        self.total_erros = erros;
        erros == 0
    }

    /// Valida o XML assinado de todas as notas pelo schema.
    pub fn validar(&mut self, config: &ConfigNFe) -> bool {
        let mut erros = 0;
        for nota in &mut self.nfe {
            if !nota.validar_xml(config) {
                erros += 1;
            }
        }
        self.conferir("validar", erros)
    }

    /// Transmite as notas assinadas em um lote.
    ///
    /// `true` indica que a SEFAZ respondeu. A situação do lote está em `retorno.cstat()` e a de
    /// cada nota, em `protnfe` da própria nota.
    pub fn enviar(&mut self, config: &ConfigNFe, num_lote: i32) -> bool {
        let notas: String = self
            .nfe
            .iter()
            .map(|nota| extrair(nota.xml_assinado(), "<NFe xmlns", "</NFe>"))
            .collect();
        let resultado = autorizar(config, num_lote, &notas, &mut self.retorno)
            .and_then(|()| self.tratar_retorno(config));
        match resultado {
            Ok(()) => {
                self.erro.clear();
                self.total_erros = 0;
                true
            }
            Err(erro) => {
                self.registrar_erro(erro);
                false
            }
        }
    }

    /// Copia cada protocolo para a nota correspondente e monta o XML das autorizadas.
    fn tratar_retorno(&mut self, config: &ConfigNFe) -> Result<(), String> {
        let mut gravacao = Ok(());
        for protocolo in &mut self.retorno.protnfe {
            let nota = (&mut self.nfe)
                .into_iter()
                .find(|nota| nota.chnfe() == protocolo.chnfe());
            let Some(nota) = nota else {
                continue;
            };
            // Uso autorizado, com alerta ou fora de prazo.
            if matches!(protocolo.cstat(), 100 | 120 | 150) {
                let assinada = extrair(nota.xml_assinado(), "<NFe xmlns", "</NFe>");
                let xml = nfe_proc(&assinada, protocolo);
                protocolo.set_xml(xml.as_str());
                nota.set_xml_autorizado(xml);
                if config.arquivos.salvar()
                    && let Err(erro) = protocolo.salvar_xml(config.caminho_nf(), "")
                {
                    gravacao = Err(format!(
                        "A nota {} foi autorizada, mas houve erro ao salvar o XML: {erro}",
                        protocolo.chnfe()
                    ));
                }
            }
            nota.protnfe = protocolo.clone();
        }
        gravacao
    }

    pub fn gerar_enviar(&mut self, config: &ConfigNFe, num_lote: i32) -> bool {
        self.gerar(config)
            && self.assinar(config)
            && self.validar(config)
            && self.enviar(config, num_lote)
    }

    pub fn load_from_file(&mut self, caminho: impl AsRef<Path>) -> bool {
        let caminho = caminho.as_ref();
        match fs::read(caminho) {
            Ok(xml) => self.importar_xml(&xml),
            Err(erro) => {
                self.registrar_erro(format!("Erro ao ler {}: {erro}", caminho.display()));
                false
            }
        }
    }

    pub fn load_from_string(&mut self, xml: &str) -> bool {
        self.importar_xml(xml.as_bytes())
    }

    pub fn total_erros(&self) -> usize {
        self.total_erros
    }

    pub fn erro(&self) -> &str {
        &self.erro
    }

    fn importar_xml(&mut self, xml: &[u8]) -> bool {
        let mut nota = Nfe::default();
        let resultado = std::str::from_utf8(xml)
            .map_err(|_| "O XML não está em UTF-8.".to_string())
            .and_then(|xml| XmlRead::new(&mut nota).importar(xml));
        match resultado {
            Ok(()) => {
                self.nfe.add_item(nota);
                true
            }
            Err(erro) => {
                self.registrar_erro(erro);
                false
            }
        }
    }

    fn registrar_erro(&mut self, mensagem: String) {
        self.total_erros = 1;
        self.erro = mensagem;
    }
}
