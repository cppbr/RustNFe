# Changelog

As mudanças relevantes do RustNFe serão registradas neste arquivo.

O formato segue [Keep a Changelog 1.1.0](https://keepachangelog.com/pt-BR/1.1.0/).
As versões seguem [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [Unreleased]

### Adicionado

- Biblioteca Rust com o ponto de entrada `RustNfe` e o módulo `NotaFiscal`.
- Enums de UF, modelo fiscal, ambiente e tipo de log, com conversões de UF, modelo e ambiente para texto.
- `Container<T>` para manter um rascunho e uma coleção de itens confirmados.
- Estruturas iniciais `Nfe` e `RetConsReciNFe`, integradas à `NotaFiscal`.
- Interface inicial das operações fiscais, leitura de arquivos e registro de erros.
- Documentação inicial do projeto e roteiro de retomada.
