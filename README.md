# RustNFe

**Um projeto experimental de Nota Fiscal Eletrônica em Rust, inspirado no CppNFe.**

> **Experimental.** A biblioteca gera, assina, valida e envia NF-e e NFC-e, e já autorizou uma NF-e e uma NFC-e em homologação. Os eventos, a inutilização e a distribuição de DF-e ainda não foram testados na SEFAZ. Não use em produção.

## Sobre o projeto

O RustNFe nasceu como um projeto de teste para aprender Rust na prática, usando como referência o módulo **CppNFe** do projeto [CppBrasil](https://github.com/cppbr/cppbrasil). O desenvolvimento segue por etapas, dos tipos básicos e da coleção de notas até o fluxo completo da NF-e.

## Convenção de nomes

- Use o nome do campo do leiaute em minúsculas, sem inserir `_` entre suas partes. Exemplos de getters são `chnfe()`, `cnpj()`, `isufemit()` e `dhemi()`. Os setters usam o prefixo `set_`, como em `set_chnfe()` e `set_dhemi()`.
- Use `snake_case` para nomes próprios da biblioteca, como `assinar_xml`, `gerar_xml` e `xml_autorizado`.

## Recursos

- Geração e leitura do XML da NF-e (modelo 55) e da NFC-e (modelo 65) no leiaute 4.00, com os grupos da Reforma Tributária.
- Assinatura com certificado A1 (PFX) e validação pelos schemas XSD.
- Autorização, consulta de status, consulta da nota, inutilização e distribuição de DF-e.
- Cancelamento e demais eventos da nota.

O DANFE não faz parte do projeto.

## Como usar

```rust
use rust_nfe::RustNfe;
use rust_nfe::base::convdf::{TpAmb, UF};

let mut nfe = RustNfe::new();
nfe.config.webservices.set_uf(UF::RO);
nfe.config.webservices.set_tpamb(TpAmb::Homologacao);
nfe.config.arquivos.set_caminho_schema("schemas");

nfe.nota_fiscal.nfe.obj.infnfe.ide.set_natop("VENDA DE MERCADORIA");
// Preencha os demais grupos e confirme a nota.
nfe.nota_fiscal.nfe.add();

if !nfe.nota_fiscal.gerar(&nfe.config) {
    eprintln!("{}", nfe.nota_fiscal.erro());
}
```

As operações retornam `false` em caso de falha, com o motivo em `erro()`. No envio, `true` indica que a SEFAZ respondeu: confira o `cstat()` do retorno para saber se a nota ou o evento foi aceito.

Os schemas XSD são os publicados no [Portal da NF-e](https://www.nfe.fazenda.gov.br/) e não acompanham o projeto.

## Exemplo

O exemplo monta uma nota com dados fictícios e mostra o XML:

```sh
cargo run --example nota
```

Para assinar, informe o certificado em `RUSTNFE_CERT_PFX` e a senha em `CPPBR_CERT_SENHA`. Para validar, informe a pasta dos schemas em `RUSTNFE_SCHEMAS_DIR`. A nota só é enviada com o argumento `--enviar`, em homologação.

## Testes

```sh
cargo test
```

Os testes que usam XML reais ou os schemas leem as pastas de `RUSTNFE_XML_DIR` e `RUSTNFE_SCHEMAS_DIR`. Sem essas variáveis, eles não verificam nada. Nunca inclua certificados, senhas ou documentos reais no repositório.

## Acompanhe o desenvolvimento

- [Changelog](CHANGELOG.md) — mudanças já incorporadas ao projeto.
- [TODO](TODO.md) — ponto de retomada e próximos passos.
