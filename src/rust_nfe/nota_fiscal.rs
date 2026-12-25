use std::{fs, path::Path};

use crate::base::container::Container;

use super::{Nfe, RetConsReciNFe};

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

    pub fn assinar(&mut self) -> bool {
        self.registrar_erro("A assinatura de XML ainda não está disponível.".into());
        false
    }

    pub fn gerar(&mut self) -> bool {
        self.registrar_erro("A geração de XML ainda não está disponível.".into());
        false
    }

    pub fn validar(&mut self) -> bool {
        self.registrar_erro("A validação de XML ainda não está disponível.".into());
        false
    }

    pub fn enviar(&mut self, _num_lote: i32) -> bool {
        self.registrar_erro("O envio à SEFAZ ainda não está disponível.".into());
        false
    }

    pub fn gerar_enviar(&mut self, num_lote: i32) -> bool {
        self.gerar() && self.assinar() && self.validar() && self.enviar(num_lote)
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
        let mensagem = if xml.is_empty() {
            "O XML está vazio."
        } else {
            "A importação de XML ainda não está disponível."
        };
        self.registrar_erro(mensagem.into());
        false
    }

    fn registrar_erro(&mut self, mensagem: String) {
        self.total_erros = 1;
        self.erro = mensagem;
    }
}
