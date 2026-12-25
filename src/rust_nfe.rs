mod classtrib;
mod config;
pub mod eventos;
pub mod grupos;
mod infnfe;
mod infnfesupl;
mod nfe;
mod nota_fiscal;
mod protnfe;
mod ret_cons_reci_nfe;
mod urlnfe;
mod wsnfe;
mod xmlread;
mod xmlwrite;

pub use classtrib::TabelaClassTrib;
pub use config::ConfigNFe;
pub use eventos::*;
pub use grupos::*;
pub use infnfe::InfNFe;
pub use infnfesupl::InfNFeSupl;
pub use nfe::Nfe;
pub use nota_fiscal::NotaFiscal;
pub use protnfe::{MensagemSefaz, ProtNFe};
pub use ret_cons_reci_nfe::RetConsReciNFe;
pub use urlnfe::UrlNFe;

/// Ponto de entrada da biblioteca.
#[derive(Debug, Default)]
pub struct RustNfe {
    pub config: ConfigNFe,
    pub nota_fiscal: NotaFiscal,
    pub eventos: EventoNotaFiscal,
}

impl RustNfe {
    pub fn new() -> Self {
        Self::default()
    }
}
