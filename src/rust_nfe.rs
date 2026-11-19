pub mod grupos;
mod infnfe;
mod infnfesupl;
mod nfe;
mod nota_fiscal;
mod protnfe;
mod ret_cons_reci_nfe;

pub use infnfe::InfNFe;
pub use infnfesupl::InfNFeSupl;
pub use nfe::Nfe;
pub use nota_fiscal::NotaFiscal;
pub use protnfe::{MensagemSefaz, ProtNFe};
pub use ret_cons_reci_nfe::RetConsReciNFe;

#[derive(Default)]
pub struct RustNfe {
    pub nota_fiscal: NotaFiscal,
}

impl RustNfe {
    pub fn new() -> Self {
        Self::default()
    }
}
