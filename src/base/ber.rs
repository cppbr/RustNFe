// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

//! Conversão de PFX em BER para DER.
//!
//! Algumas certificadoras emitem o PFX com tamanhos indefinidos e textos divididos em partes. O
//! BER permite isso, mas a leitura do PFX só aceita DER.

const SEQUENCE: u8 = 0x30;
const OCTET_STRING: u8 = 0x04;
const OCTET_STRING_EM_PARTES: u8 = 0x24;
const CONTEXTO_0: u8 = 0xA0;
const OID_DATA: &[u8] = &[
    0x06, 0x09, 0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x07, 0x01,
];
const PROFUNDIDADE_MAXIMA: usize = 32;

/// Converte o PFX para DER. Devolve `None` se o arquivo não for um PFX em BER válido.
///
/// O resumo que protege a integridade é calculado sobre o conteúdo original e deixaria de
/// conferir, por isso é retirado. Uma senha errada continua impedindo a leitura das chaves.
pub(crate) fn pfx_para_der(pfx: &[u8]) -> Option<Vec<u8>> {
    let (raiz, _) = No::ler(pfx, 0)?;
    let Conteudo::Filhos(mut campos) = raiz.conteudo else {
        return None;
    };
    // PFX: versão, conteúdo e resumo.
    if raiz.tag != SEQUENCE || !(2..=3).contains(&campos.len()) {
        return None;
    }
    campos.truncate(2);
    No {
        tag: SEQUENCE,
        conteudo: Conteudo::Filhos(campos),
    }
    .der(0)
}

struct No<'a> {
    tag: u8,
    conteudo: Conteudo<'a>,
}

enum Conteudo<'a> {
    Valor(&'a [u8]),
    Filhos(Vec<No<'a>>),
}

impl<'a> No<'a> {
    /// Lê um elemento e devolve o que sobra depois dele.
    fn ler(dados: &'a [u8], nivel: usize) -> Option<(Self, &'a [u8])> {
        let (&tag, resto) = dados.split_first()?;
        // O PFX não usa tags de mais de um byte.
        if nivel > PROFUNDIDADE_MAXIMA || tag & 0x1F == 0x1F {
            return None;
        }
        let composto = tag & 0x20 != 0;
        let (tamanho, resto) = ler_tamanho(resto)?;
        let Some(tamanho) = tamanho else {
            if !composto {
                return None;
            }
            let (filhos, resto) = Self::ler_ate_o_fim(resto, nivel)?;
            let conteudo = Conteudo::Filhos(filhos);
            return Some((Self { tag, conteudo }, resto));
        };
        let (valor, resto) = resto.split_at_checked(tamanho)?;
        let conteudo = if composto {
            Conteudo::Filhos(Self::ler_todos(valor, nivel)?)
        } else {
            Conteudo::Valor(valor)
        };
        Some((Self { tag, conteudo }, resto))
    }

    fn ler_todos(mut dados: &'a [u8], nivel: usize) -> Option<Vec<Self>> {
        let mut filhos = Vec::new();
        while !dados.is_empty() {
            let (filho, resto) = Self::ler(dados, nivel + 1)?;
            filhos.push(filho);
            dados = resto;
        }
        Some(filhos)
    }

    /// Lê os elementos até a marca de fim do tamanho indefinido, dois bytes zerados.
    fn ler_ate_o_fim(mut dados: &'a [u8], nivel: usize) -> Option<(Vec<Self>, &'a [u8])> {
        let mut filhos = Vec::new();
        loop {
            if let Some(resto) = dados.strip_prefix(&[0, 0]) {
                return Some((filhos, resto));
            }
            let (filho, resto) = Self::ler(dados, nivel + 1)?;
            filhos.push(filho);
            dados = resto;
        }
    }

    /// Junta um OCTET STRING, inteiro ou dividido em partes.
    fn juntar(&self, saida: &mut Vec<u8>) -> Option<()> {
        match (&self.conteudo, self.tag) {
            (Conteudo::Valor(valor), OCTET_STRING) => saida.extend_from_slice(valor),
            (Conteudo::Filhos(partes), OCTET_STRING_EM_PARTES) => {
                for parte in partes {
                    parte.juntar(saida)?;
                }
            }
            _ => return None,
        }
        Some(())
    }

    fn der(&self, nivel: usize) -> Option<Vec<u8>> {
        if nivel > PROFUNDIDADE_MAXIMA {
            return None;
        }
        let filhos = match &self.conteudo {
            Conteudo::Valor(valor) => return Some(codificar(self.tag, valor)),
            Conteudo::Filhos(filhos) => filhos,
        };
        if self.tag == OCTET_STRING_EM_PARTES {
            let mut valor = Vec::new();
            self.juntar(&mut valor)?;
            return Some(codificar(OCTET_STRING, &valor));
        }
        let mut saida = Vec::new();
        for (posicao, filho) in filhos.iter().enumerate() {
            let anterior = posicao.checked_sub(1).map(|anterior| &filhos[anterior]);
            let codificado = match (&filho.conteudo, anterior) {
                (Conteudo::Filhos(partes), Some(anterior))
                    if self.tag == SEQUENCE && filho.tag == CONTEXTO_0 =>
                {
                    filho.conteudo_de(partes, posicao, anterior, nivel)?
                }
                _ => filho.der(nivel + 1)?,
            };
            saida.extend(codificado);
        }
        Some(codificar(self.tag, &saida))
    }

    /// Converte o campo `[0]` do PKCS#7, que depende do que vem antes dele.
    fn conteudo_de(
        &self,
        partes: &[No],
        posicao: usize,
        anterior: &No,
        nivel: usize,
    ) -> Option<Vec<u8>> {
        let mut valor = Vec::new();
        // EncryptedContentInfo: tipo, algoritmo e o texto cifrado, aqui dividido em partes.
        if posicao == 2 && anterior.tag == SEQUENCE {
            for parte in partes {
                parte.juntar(&mut valor)?;
            }
            return Some(codificar(0x80, &valor));
        }
        // ContentInfo do tipo `data`: o texto guarda outra estrutura, que também precisa de DER.
        if posicao == 1 && partes.len() == 1 && anterior.der(nivel + 1)? == OID_DATA {
            partes[0].juntar(&mut valor)?;
            let (interno, resto) = No::ler(&valor, nivel + 1)?;
            if !resto.is_empty() {
                return None;
            }
            let interno = codificar(OCTET_STRING, &interno.der(nivel + 1)?);
            return Some(codificar(CONTEXTO_0, &interno));
        }
        self.der(nivel + 1)
    }
}

/// Lê o tamanho. `None` dentro do resultado indica tamanho indefinido.
fn ler_tamanho(dados: &[u8]) -> Option<(Option<usize>, &[u8])> {
    let (&primeiro, resto) = dados.split_first()?;
    match primeiro {
        0..=0x7F => Some((Some(primeiro.into()), resto)),
        0x80 => Some((None, resto)),
        0x81..=0x84 => {
            let (bytes, resto) = resto.split_at_checked((primeiro & 0x7F).into())?;
            let tamanho = bytes
                .iter()
                .fold(0, |total, byte| total << 8 | usize::from(*byte));
            Some((Some(tamanho), resto))
        }
        _ => None,
    }
}

fn codificar(tag: u8, valor: &[u8]) -> Vec<u8> {
    let mut saida = vec![tag];
    let tamanho = valor.len();
    if tamanho < 0x80 {
        saida.push(tamanho as u8);
    } else {
        let bytes = tamanho.to_be_bytes();
        let inicio = bytes.iter().take_while(|byte| **byte == 0).count();
        saida.push(0x80 | (bytes.len() - inicio) as u8);
        saida.extend_from_slice(&bytes[inicio..]);
    }
    saida.extend_from_slice(valor);
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    fn indefinido(tag: u8, valor: &[u8]) -> Vec<u8> {
        [&[tag, 0x80], valor, &[0, 0]].concat()
    }

    #[test]
    fn converte_tamanho_indefinido_e_partes() {
        // SafeContents vazio, dividido em duas partes e com tamanho indefinido.
        let interno = indefinido(SEQUENCE, &[]);
        let partes = [
            codificar(OCTET_STRING, &interno[..1]),
            codificar(OCTET_STRING, &interno[1..]),
        ]
        .concat();
        let texto = indefinido(OCTET_STRING_EM_PARTES, &partes);
        let info = [OID_DATA, &indefinido(CONTEXTO_0, &texto)].concat();
        let versao = [0x02, 0x01, 0x03];
        let resumo = codificar(SEQUENCE, &[]);
        let pfx = [&versao[..], &indefinido(SEQUENCE, &info), &resumo].concat();
        let pfx = indefinido(SEQUENCE, &pfx);

        let conteudo = codificar(CONTEXTO_0, &codificar(OCTET_STRING, &[SEQUENCE, 0]));
        let info = codificar(SEQUENCE, &[OID_DATA, &conteudo].concat());
        let esperado = codificar(SEQUENCE, &[&versao[..], &info].concat());
        assert_eq!(pfx_para_der(&pfx), Some(esperado));
    }

    #[test]
    fn junta_o_texto_cifrado() {
        let partes = [
            codificar(OCTET_STRING, b"abc"),
            codificar(OCTET_STRING, b"de"),
        ]
        .concat();
        let algoritmo = codificar(SEQUENCE, &[]);
        let info = [OID_DATA, &algoritmo, &indefinido(CONTEXTO_0, &partes)].concat();
        let info = indefinido(SEQUENCE, &info);
        let esperado = [OID_DATA, &algoritmo, &codificar(0x80, b"abcde")].concat();
        let (no, _) = No::ler(&info, 0).unwrap();
        assert_eq!(no.der(0), Some(codificar(SEQUENCE, &esperado)));
    }

    #[test]
    fn recusa_dados_invalidos() {
        assert_eq!(pfx_para_der(b""), None);
        assert_eq!(pfx_para_der(b"texto qualquer"), None);
        assert_eq!(pfx_para_der(&[SEQUENCE, 0x80, 0x02, 0x01]), None);
        assert_eq!(
            pfx_para_der(&[SEQUENCE, 0x84, 0xFF, 0xFF, 0xFF, 0xFF]),
            None
        );
        assert_eq!(pfx_para_der(&[SEQUENCE, 0x80].repeat(1000)), None);
    }

    #[test]
    fn codifica_tamanhos_longos() {
        assert_eq!(codificar(4, &[0; 127])[..2], [4, 0x7F]);
        assert_eq!(codificar(4, &[0; 200])[..3], [4, 0x81, 200]);
        assert_eq!(codificar(4, &[0; 300])[..4], [4, 0x82, 1, 44]);
    }
}
