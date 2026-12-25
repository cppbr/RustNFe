use super::{InfNFe, InfNFeSupl, ProtNFe};

/// Representa uma nota fiscal eletrônica individual.
#[derive(Debug, Clone, Default)]
pub struct Nfe {
    chave_acesso: String,
    xml_original: String,
    xml_assinado: String,
    xml_autorizado: String,
    pub erro: String,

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
}
