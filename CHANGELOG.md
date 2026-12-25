# Changelog

As mudanças relevantes do RustNFe serão registradas neste arquivo.

O formato segue [Keep a Changelog 1.1.0](https://keepachangelog.com/pt-BR/1.1.0/).
As versões seguem [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [Unreleased]

### Adicionado

- Biblioteca Rust com o ponto de entrada `RustNfe` e os módulos `config`, `nota_fiscal` e `eventos`.
- `Container<T>` para manter um rascunho e uma coleção de itens confirmados.
- Modelo completo da NF-e e da NFC-e no leiaute 4.00, com os grupos da Reforma Tributária.
- Enums e conversões da NF-e, com os eventos aceitos pela CppNFe.
- `ConfigNFe`, com pastas de arquivos, serviços web, proxy e certificado A1 (PFX, inclusive em BER e com RC2-40).
- `TabelaClassTrib`, que valida os grupos do IBS e da CBS pela tabela cClassTrib.
- `UrlNFe`, com os endereços por UF, contingência e consulta do QR Code.
- Geração e leitura do XML da nota, com o QR Code da NFC-e.
- Assinatura XMLDSig e validação pelos schemas XSD, sem bibliotecas nativas adicionais.
- Autorização síncrona e assíncrona, com compactação opcional do lote.
- Consulta do status do serviço, consulta da nota, inutilização e distribuição de DF-e.
- Eventos em lote por `EnvEvento`: carta de correção, EPEC, manifestação do destinatário, ator interessado, ECONF, comprovante e insucesso na entrega, prorrogação de ICMS e eventos da Reforma Tributária.
- Cancelamento e cancelamento por substituição por `CancNFe`.
- Exemplo `nota`, com dados fictícios.
