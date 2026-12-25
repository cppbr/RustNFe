use crate::base::container::Container;

use super::grupos::{
    Agropecuario, AutXML, Avulsa, Cana, Cobr, Compra, Dest, Det, Emit, Entrega, Exporta, Ide,
    InfAdic, InfIntermed, InfRespTec, Pag, Retirada, Total, Transp,
};

/// Representa o grupo `infNFe` da nota fiscal eletrônica.
#[derive(Debug, Clone, Default)]
pub struct InfNFe {
    versao: String,
    id: String,

    pub ide: Ide,
    pub emit: Emit,
    pub avulsa: Avulsa,
    pub dest: Dest,
    pub retirada: Retirada,
    pub entrega: Entrega,
    pub autxml: Container<AutXML>,
    pub det: Container<Det>,
    pub total: Total,
    pub transp: Transp,
    pub cobr: Cobr,
    pub pag: Pag,
    pub infintermed: InfIntermed,
    pub infadic: InfAdic,
    pub exporta: Exporta,
    pub compra: Compra,
    pub cana: Cana,
    pub infresptec: InfRespTec,
    pub agropecuario: Agropecuario,
}

impl InfNFe {
    pub fn clear(&mut self) {
        *self = Self::default();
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

    pub fn set_id(&mut self, id: impl Into<String>) {
        self.id = id.into();
    }
}
