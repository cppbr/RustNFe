// Copyright 2022 João Elson
// SPDX-License-Identifier: Apache-2.0

//! Envio de mensagens por HTTPS com o certificado do contribuinte.

use std::{
    fs,
    io::{ErrorKind, Read, Write},
    net::{TcpStream, ToSocketAddrs},
    time::Duration,
};

use base64::{Engine, prelude::BASE64_STANDARD};
use native_tls::{Certificate, Protocol, TlsConnector};

use super::certificado::Certificado;
use super::config::{ConfWebServices, ProtocoloTls};

const TIMEOUT_PADRAO: u32 = 15_000;
/// Limite da resposta, para não esgotar a memória com um servidor defeituoso.
const RESPOSTA_MAXIMA: usize = 64 << 20;

/// Endereço `https` separado em host, porta e caminho.
#[derive(Debug, PartialEq)]
struct Endereco<'a> {
    host: &'a str,
    porta: u16,
    caminho: &'a str,
}

fn separar_url(url: &str) -> Result<Endereco<'_>, String> {
    let invalido = || format!("Endereço do webservice inválido: {url}");
    let resto = url.trim().strip_prefix("https://").ok_or_else(invalido)?;
    let (servidor, caminho) = match resto.find('/') {
        Some(posicao) => resto.split_at(posicao),
        None => (resto, "/"),
    };
    let (host, porta) = match servidor.rsplit_once(':') {
        Some((host, porta)) => (host, porta.parse().map_err(|_| invalido())?),
        None => (servidor, 443),
    };
    let texto_seguro = url.trim().bytes().all(|byte| byte.is_ascii_graphic());
    if host.is_empty() || host.contains(['@', '[']) || !texto_seguro {
        return Err(invalido());
    }
    Ok(Endereco {
        host,
        porta,
        caminho,
    })
}

/// Envia a mensagem por POST e devolve o corpo da resposta.
pub(crate) fn postar(
    url: &str,
    dados: &str,
    content_type: &str,
    config: &ConfWebServices,
    certificado: &Certificado,
) -> Result<String, String> {
    let endereco = separar_url(url)?;
    let conector = conector(config, certificado)?;
    let timeout = match config.timeout_conexao() {
        0 => TIMEOUT_PADRAO,
        timeout => timeout,
    };
    let socket = conectar(&endereco, config, Duration::from_millis(timeout.into()))?;
    let mut conexao = conector.connect(endereco.host, socket).map_err(|erro| {
        format!(
            "Erro ao criar a conexão segura com {}: {erro}",
            endereco.host
        )
    })?;

    let host = if endereco.porta == 443 {
        endereco.host.to_string()
    } else {
        format!("{}:{}", endereco.host, endereco.porta)
    };
    let pedido = format!(
        "POST {} HTTP/1.1\r\nHost: {host}\r\nContent-Type: {content_type}\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{dados}",
        endereco.caminho,
        dados.len()
    );
    conexao
        .write_all(pedido.as_bytes())
        .and_then(|()| conexao.flush())
        .map_err(|erro| format!("Erro ao enviar os dados: {erro}"))?;
    let corpo = ler_resposta(&mut conexao)?;
    let _ = conexao.shutdown();
    String::from_utf8(corpo).map_err(|_| "A resposta do webservice não está em UTF-8.".into())
}

fn conector(config: &ConfWebServices, certificado: &Certificado) -> Result<TlsConnector, String> {
    let mut opcoes = TlsConnector::builder();
    opcoes.identity(certificado.identidade_tls()?);
    let (minimo, maximo) = match config.protocolo_tls() {
        ProtocoloTls::Seguros => (Protocol::Tlsv12, None),
        ProtocoloTls::Tls12 => (Protocol::Tlsv12, Some(Protocol::Tlsv12)),
        ProtocoloTls::Tls10OuSuperior => (Protocol::Tlsv10, None),
    };
    opcoes.min_protocol_version(Some(minimo));
    opcoes.max_protocol_version(maximo);
    if !config.verificar_tls() {
        opcoes.danger_accept_invalid_certs(true);
        opcoes.danger_accept_invalid_hostnames(true);
    }
    // As raízes da ICP-Brasil costumam faltar no repositório do sistema.
    for caminho in certificado.caminhos_ac() {
        let bytes = fs::read(caminho).map_err(|erro| format!("Erro ao ler {caminho}: {erro}"))?;
        let erro = |erro| format!("Certificado de AC inválido em {caminho}: {erro}");
        if bytes.starts_with(b"-----BEGIN") {
            for ac in Certificate::stack_from_pem(&bytes).map_err(erro)? {
                opcoes.add_root_certificate(ac);
            }
        } else {
            opcoes.add_root_certificate(Certificate::from_der(&bytes).map_err(erro)?);
        }
    }
    opcoes
        .build()
        .map_err(|erro| format!("Erro ao preparar a conexão segura: {erro}"))
}

fn conectar(
    destino: &Endereco,
    config: &ConfWebServices,
    timeout: Duration,
) -> Result<TcpStream, String> {
    let proxy = config.proxy_host();
    if proxy.is_empty() {
        return abrir_socket(destino.host, destino.porta, timeout);
    }
    let mut socket = abrir_socket(proxy, config.proxy_port(), timeout)?;
    let alvo = format!("{}:{}", destino.host, destino.porta);
    let mut pedido = format!("CONNECT {alvo} HTTP/1.1\r\nHost: {alvo}\r\n");
    if !config.proxy_user().is_empty() {
        let credencial = format!("{}:{}", config.proxy_user(), config.proxy_password());
        pedido.push_str(&format!(
            "Proxy-Authorization: Basic {}\r\n",
            BASE64_STANDARD.encode(credencial)
        ));
    }
    pedido.push_str("\r\n");
    socket
        .write_all(pedido.as_bytes())
        .map_err(|erro| format!("Erro ao enviar os dados ao proxy: {erro}"))?;

    // Lê byte a byte para não consumir o início da negociação TLS.
    let mut cabecalho = Vec::new();
    let mut byte = [0];
    while !cabecalho.ends_with(b"\r\n\r\n") {
        let lidos = socket.read(&mut byte).map_err(erro_de_leitura)?;
        if lidos == 0 || cabecalho.len() > 16 << 10 {
            return Err("Resposta inválida do proxy.".into());
        }
        cabecalho.push(byte[0]);
    }
    let cabecalho = String::from_utf8_lossy(&cabecalho);
    let situacao = cabecalho.lines().next().unwrap_or_default();
    if situacao.split(' ').nth(1) != Some("200") {
        return Err(format!("O proxy recusou a conexão: {situacao}"));
    }
    Ok(socket)
}

fn abrir_socket(host: &str, porta: u16, timeout: Duration) -> Result<TcpStream, String> {
    let enderecos = (host, porta)
        .to_socket_addrs()
        .map_err(|erro| format!("Erro ao identificar o host {host}: {erro}"))?;
    let mut motivo = String::from("nenhum endereço encontrado");
    for endereco in enderecos {
        let aberto = TcpStream::connect_timeout(&endereco, timeout).and_then(|socket| {
            socket.set_read_timeout(Some(timeout))?;
            socket.set_write_timeout(Some(timeout))?;
            Ok(socket)
        });
        match aberto {
            Ok(socket) => return Ok(socket),
            Err(erro) => motivo = erro.to_string(),
        }
    }
    Err(format!(
        "Erro ao conectar ao servidor {host}:{porta}: {motivo}"
    ))
}

fn erro_de_leitura(erro: std::io::Error) -> String {
    if matches!(erro.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) {
        "Erro ao ler os dados retornados: tempo de resposta esgotado.".into()
    } else {
        format!("Erro ao ler os dados retornados: {erro}")
    }
}

/// Lê até o fim indicado pelo cabeçalho ou, sem indicação, até a conexão fechar.
fn ler_resposta(conexao: &mut impl Read) -> Result<Vec<u8>, String> {
    let mut dados = Vec::new();
    let mut bloco = [0; 8192];
    loop {
        if let Some(corpo) = extrair_corpo(&dados, false)? {
            return Ok(corpo);
        }
        if dados.len() > RESPOSTA_MAXIMA {
            return Err("A resposta do webservice excede o tamanho aceito.".into());
        }
        match conexao.read(&mut bloco) {
            Ok(0) => break,
            Ok(lidos) => dados.extend_from_slice(&bloco[..lidos]),
            Err(erro) if erro.kind() == ErrorKind::Interrupted => {}
            // Alguns servidores fecham a conexão sem avisar o fim da sessão TLS.
            Err(erro)
                if matches!(
                    erro.kind(),
                    ErrorKind::UnexpectedEof | ErrorKind::ConnectionReset
                ) && !dados.is_empty() =>
            {
                break;
            }
            Err(erro) => return Err(erro_de_leitura(erro)),
        }
    }
    extrair_corpo(&dados, true)?
        .ok_or_else(|| "Erro ao ler os dados retornados: resposta HTTP incompleta.".into())
}

/// Corpo da resposta, ou `None` enquanto ela não estiver completa.
fn extrair_corpo(dados: &[u8], fechada: bool) -> Result<Option<Vec<u8>>, String> {
    let Some(fim) = dados.windows(4).position(|janela| janela == b"\r\n\r\n") else {
        return Ok(None);
    };
    let cabecalho = String::from_utf8_lossy(&dados[..fim]);
    let corpo = &dados[fim + 4..];
    let valor = |nome: &str| {
        cabecalho.lines().skip(1).find_map(|linha| {
            let (chave, valor) = linha.split_once(':')?;
            chave
                .trim()
                .eq_ignore_ascii_case(nome)
                .then(|| valor.trim().to_ascii_lowercase())
        })
    };
    let completo = if valor("Transfer-Encoding").is_some_and(|valor| valor.contains("chunked")) {
        juntar_blocos(corpo)?
    } else if let Some(tamanho) = valor("Content-Length").and_then(|valor| valor.parse().ok()) {
        corpo.get(..tamanho).map(<[u8]>::to_vec)
    } else {
        fechada.then(|| corpo.to_vec())
    };
    let Some(completo) = completo else {
        return Ok(None);
    };
    // Falha SOAP chega com situação 500 e corpo. Sem corpo, a situação é a única informação.
    if completo.is_empty() {
        let situacao = cabecalho.lines().next().unwrap_or_default();
        return Err(format!("O webservice respondeu sem conteúdo: {situacao}"));
    }
    Ok(Some(completo))
}

fn juntar_blocos(mut corpo: &[u8]) -> Result<Option<Vec<u8>>, String> {
    let invalido = || "Erro ao ler os dados retornados: resposta em blocos inválida.".to_string();
    let mut saida = Vec::new();
    loop {
        let Some(fim) = corpo.windows(2).position(|janela| janela == b"\r\n") else {
            return Ok(None);
        };
        let linha = std::str::from_utf8(&corpo[..fim]).map_err(|_| invalido())?;
        let tamanho = linha.split(';').next().unwrap_or_default().trim();
        let tamanho = usize::from_str_radix(tamanho, 16).map_err(|_| invalido())?;
        corpo = &corpo[fim + 2..];
        if tamanho == 0 {
            return Ok(Some(saida));
        }
        if tamanho > RESPOSTA_MAXIMA {
            return Err(invalido());
        }
        if corpo.len() < tamanho + 2 {
            return Ok(None);
        }
        saida.extend_from_slice(&corpo[..tamanho]);
        corpo = &corpo[tamanho + 2..];
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn separa_o_endereco() {
        assert_eq!(
            separar_url("https://nfe.exemplo.gov.br:8443/ws/servico4.asmx?x=1"),
            Ok(Endereco {
                host: "nfe.exemplo.gov.br",
                porta: 8443,
                caminho: "/ws/servico4.asmx?x=1",
            })
        );
        assert_eq!(separar_url("https://a.br").unwrap().caminho, "/");
        for url in ["", "http://a.br/", "https:///x", "https://a.br/x\r\nY: z"] {
            assert!(separar_url(url).is_err(), "{url}");
        }
    }

    #[test]
    fn le_a_resposta_ate_o_fim_indicado() {
        // O que vem depois do fim indicado não faz parte da resposta.
        let casos = [
            "HTTP/1.1 200 OK\r\ncontent-length: 5\r\n\r\n<a/>\nsobra",
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2;x=1\r\n<a\r\n3\r\n/>\n\r\n0\r\n\r\n",
            "HTTP/1.1 500 Erro\r\nServer: x\r\n\r\n<a/>\n",
        ];
        for caso in casos {
            assert_eq!(ler_resposta(&mut caso.as_bytes()).unwrap(), b"<a/>\n");
        }
    }

    #[test]
    fn recusa_resposta_incompleta_ou_vazia() {
        for caso in [
            "",
            "HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\n<a/>",
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n9\r\n<a/>",
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nxyz\r\n<a/>",
            "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n",
        ] {
            assert!(ler_resposta(&mut caso.as_bytes()).is_err(), "{caso}");
        }
    }
}
