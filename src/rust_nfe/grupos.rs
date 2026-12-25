// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

//! Grupos de dados que compõem a NF-e.

mod adi;
mod agropecuario;
mod arma;
mod autxml;
mod avulsa;
mod cana;
mod card;
mod cide;
mod cobr;
mod cofins;
mod cofinsst;
mod comb;
mod compra;
mod compragov;
mod contranotapr;
mod deduc;
mod dest;
mod det;
mod detexport;
mod detpag;
mod dfereferenciado;
mod di;
mod dup;
mod emit;
mod encerrante;
mod enderdest;
mod enderemit;
mod entrega;
mod exporta;
mod exportind;
mod fat;
mod fordia;
mod gcred;
mod ibscbs;
mod ibscbsmono;
mod ibscbstot;
mod icms;
mod icmstot;
mod icmsufdest;
mod ide;
mod identificacaoadicional;
mod identprod;
mod ii;
mod imposto;
mod impostodevol;
mod infadic;
mod infintermed;
mod infresptec;
mod ipi;
mod is;
mod issqn;
mod issqntot;
mod lacres;
mod med;
mod nfref;
mod obscont;
mod obsfisco;
mod obsitem;
mod origcomb;
mod pag;
mod pagantecipado;
mod pis;
mod pisst;
mod procref;
mod prod;
mod rastro;
mod reboque;
mod refecf;
mod refnf;
mod refnfp;
mod retirada;
mod rettransp;
mod rettrib;
mod total;
mod transp;
mod transporta;
mod veicprod;
mod veictransp;
mod vol;

pub use adi::Adi;
pub use agropecuario::{Agropecuario, Defensivo, GuiaTransito};
pub use arma::Arma;
pub use autxml::AutXML;
pub use avulsa::Avulsa;
pub use cana::Cana;
pub use card::Card;
pub use cide::Cide;
pub use cobr::Cobr;
pub use cofins::Cofins;
pub use cofinsst::CofinsST;
pub use comb::Comb;
pub use compra::Compra;
pub use compragov::GCompraGov;
pub use contranotapr::GContranotaPR;
pub use deduc::Deduc;
pub use dest::Dest;
pub use det::Det;
pub use detexport::DetExport;
pub use detpag::DetPag;
pub use dfereferenciado::DfeReferenciado;
pub use di::Di;
pub use dup::Dup;
pub use emit::Emit;
pub use encerrante::Encerrante;
pub use enderdest::EnderDest;
pub use enderemit::EnderEmit;
pub use entrega::Entrega;
pub use exporta::Exporta;
pub use exportind::ExportInd;
pub use fat::Fat;
pub use fordia::ForDia;
pub use gcred::GCred;
pub use ibscbs::{
    GALCZFMCBS, GAjusteCompet, GCBS, GCBSSN, GCredPres, GCredPresIBSZFM, GCredPresOper, GDevTrib,
    GDif, GEstornoCred, GIBSCBS, GIBSMun, GIBSSN, GIBSUF, GRed, GRedBC, GTransfCred,
    GTribCompraGov, GTribRegular, GTribSN, IbsCbs,
};
pub use ibscbsmono::{
    GCBSMonoAdRem, GCBSMonoAdValorem, GCBSMonoPadraoAdRem, GCBSMonoPadraoAdValorem, GCBSMonoRet,
    GCBSMonoRetenAdRem, GCBSMonoRetenAdValorem, GCBSpBioDiferenca, GIBSCBSMono, GIBSMonoAdRem,
    GIBSMonoAdValorem, GIBSMonoPadraoAdRem, GIBSMonoPadraoAdValorem, GIBSMonoRet,
    GIBSMonoRetenAdRem, GIBSMonoRetenAdValorem, GIBSpBioDiferenca,
};
pub use ibscbstot::{
    GCBSTot, GEstornoCredTot, GIBSMunTot, GIBSTot, GIBSUFTot, GMonoTot, GTribSNTot, IbsCbsTot,
    IsTot,
};
pub use icms::Icms;
pub use icmstot::IcmsTot;
pub use icmsufdest::IcmsUFDest;
pub use ide::Ide;
pub use identificacaoadicional::GIdentificacaoAdicional;
pub use identprod::IdentProd;
pub use ii::Ii;
pub use imposto::Imposto;
pub use impostodevol::ImpostoDevol;
pub use infadic::InfAdic;
pub use infintermed::InfIntermed;
pub use infresptec::InfRespTec;
pub use ipi::Ipi;
pub use is::Is;
pub use issqn::IssQN;
pub use issqntot::IssQNtot;
pub use lacres::Lacres;
pub use med::Med;
pub use nfref::NFRef;
pub use obscont::ObsCont;
pub use obsfisco::ObsFisco;
pub use obsitem::ObsItem;
pub use origcomb::OrigComb;
pub use pag::Pag;
pub use pagantecipado::GPagAntecipado;
pub use pis::Pis;
pub use pisst::PisST;
pub use procref::ProcRef;
pub use prod::Prod;
pub use rastro::Rastro;
pub use reboque::Reboque;
pub use refecf::RefECF;
pub use refnf::RefNF;
pub use refnfp::RefNFP;
pub use retirada::Retirada;
pub use rettransp::RetTransp;
pub use rettrib::RetTrib;
pub use total::Total;
pub use transp::Transp;
pub use transporta::Transporta;
pub use veicprod::VeicProd;
pub use veictransp::VeicTransp;
pub use vol::Vol;
