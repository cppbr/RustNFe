// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

//! Eventos e consultas da nota nos serviços web.

mod canc_nfe;
mod cons_sit_nfe;
mod det_evento_rtc;
mod env_evento;
mod inf_evento;
mod inut_nfe;
mod leitura;
mod nfe_distribuicao_dfe;
mod ret_cons_sit_nfe;
mod ret_cons_stat_serv;
mod ret_env_evento;
mod ret_evento_canc_nfe;
mod status_servico;
mod t_evento;

pub use canc_nfe::CancNFe;
pub use cons_sit_nfe::ConsSitNFe;
pub use det_evento_rtc::*;
pub use env_evento::EnvEvento;
pub use inf_evento::*;
pub use inut_nfe::{InfInut, InutNFe, RetInutNFe};
pub use nfe_distribuicao_dfe::{
    ConsChNFe, ConsNSU, DistDFeInt, DistNSU, DocZip, LoteDistDFeInt, NFeDistribuicaoDFe, ResEvento,
    ResNFe, RetDistDFeInt,
};
pub use ret_cons_sit_nfe::{ProcEventoNFe, RetCancNFe, RetConsSitNFe};
pub use ret_cons_stat_serv::RetConsStatServ;
pub use ret_env_evento::{InfEventoRet, RetEnvEvento, RetEvento};
pub use ret_evento_canc_nfe::RetEventoCancNFe;
pub use status_servico::StatusServico;
pub use t_evento::TEvento;

/// Reúne os serviços da SEFAZ relacionados à nota, além da autorização.
#[derive(Debug, Clone, Default)]
pub struct EventoNotaFiscal {
    pub status_servico: StatusServico,
    pub env_evento: EnvEvento,
    pub cons_sit_nfe: ConsSitNFe,
    pub canc_nfe: CancNFe,
    pub inut_nfe: InutNFe,
    pub nfe_distribuicao_dfe: NFeDistribuicaoDFe,
}

impl EventoNotaFiscal {
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}
