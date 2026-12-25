// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

use super::leitura::ler_campos;
use crate::base::convdf::{str_to_tp_amb, tp_amb_to_str};
use crate::base::utilitario::{ler_data, para_int};
use crate::base::xml::XmlLeitor;
use crate::convnf::{WebServicesNF, versao_nf_to_str};
use crate::rust_nfe::wsnfe::{Servico, codigo_uf, mensagem, validar};
use crate::rust_nfe::{ConfigNFe, RetConsStatServ};

/// Consulta a situação do serviço de autorização.
#[derive(Debug, Clone, Default)]
pub struct StatusServico {
    pub retorno: RetConsStatServ,
    erro: String,
}

impl StatusServico {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn erro(&self) -> &str {
        &self.erro
    }

    /// `true` indica que a SEFAZ respondeu. O serviço está em operação com
    /// `retorno.cstat()` igual a 107.
    pub fn status(&mut self, config: &ConfigNFe) -> bool {
        self.erro = self.consultar(config).err().unwrap_or_default();
        self.erro.is_empty()
    }

    fn consultar(&mut self, config: &ConfigNFe) -> Result<(), String> {
        self.retorno.clear();
        let versao = versao_nf_to_str(config.versao());
        let xml = mensagem(
            "consStatServ",
            versao,
            &[
                ("tpAmb", tp_amb_to_str(config.webservices.tpamb())),
                ("cUF", &codigo_uf(config)?.to_string()),
                ("xServ", "STATUS"),
            ],
        );
        validar(config, &xml, &format!("consStatServ_v{versao}.xsd"))?;
        let resposta = Servico::new(config, WebServicesNF::NFeStatusServico)
            .enviar(&xml, "retConsStatServ")?;
        validar(config, &resposta, &format!("retConsStatServ_v{versao}.xsd"))
            .map_err(|erro| format!("O retorno do webservice não é válido. {erro}"))?;
        self.ler(&resposta)
    }

    fn ler(&mut self, resposta: &str) -> Result<(), String> {
        let xml = &mut XmlLeitor::new(resposta)?;
        let retorno = &mut self.retorno;
        retorno.set_versao(xml.atributo("versao"));
        ler_campos(xml, |nome, valor| match nome {
            "tpAmb" => retorno.set_tpamb(str_to_tp_amb(&valor)),
            "verAplic" => retorno.set_veraplic(valor),
            "cStat" => retorno.set_cstat(para_int(&valor)),
            "xMotivo" => retorno.set_xmotivo(valor),
            "cUF" => retorno.set_cuf(para_int(&valor)),
            "dhRecbto" => retorno.set_dhrecbto(ler_data(&valor)),
            "tMed" => retorno.set_tmed(para_int(&valor)),
            "dhRetorno" => retorno.set_dhretorno(ler_data(&valor)),
            "xObs" => retorno.set_xobs(valor),
            _ => {}
        });
        Ok(())
    }
}
