# RustNFe

**Um projeto experimental de Nota Fiscal Eletrônica em Rust, inspirado no CppNFe.**

> **Em desenvolvimento.** A estrutura da biblioteca está tomando forma. A leitura de NF-e, a geração e assinatura do XML, a validação e o envio à SEFAZ ainda estão pendentes.

## Sobre o projeto

O RustNFe nasceu como um projeto de teste para aprender Rust na prática, usando como referência o módulo **CppNFe** do projeto [CppBrasil](https://github.com/cppbr/cppbrasil). O desenvolvimento segue por etapas, dos tipos básicos e da coleção de notas até o fluxo completo da NF-e.

## Convenção de nomes

- Use o nome do campo do leiaute em minúsculas, sem inserir `_` entre suas partes. Exemplos de getters são `chnfe()`, `cnpj()`, `isufemit()` e `dhemi()`. Os setters usam o prefixo `set_`, como em `set_chnfe()` e `set_dhemi()`.
- Use `snake_case` para nomes próprios da biblioteca, como `assinar_xml`, `gerar_xml` e `xml_autorizado`.

## Experimente localmente

Com Rust e Cargo instalados, rode na pasta do projeto:

```sh
cargo check
```

Esse comando verifica se a biblioteca compila.

## Acompanhe o desenvolvimento

- [Changelog](CHANGELOG.md) — mudanças já incorporadas ao projeto.
- [TODO](TODO.md) — ponto de retomada e próximos passos.
