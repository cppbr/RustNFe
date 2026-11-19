# TODO

## Onde paramos em 17/11/2026

- [x] Inicializar a biblioteca e integrar `NotaFiscal` ao ponto de entrada `RustNfe`.
- [x] Portar os tipos base de `convdf.h` e as conversões para texto usadas no XML.
- [x] Criar `Container<T>` com rascunho e itens confirmados.
- [x] Criar os campos básicos de `Nfe` e `RetConsReciNFe` e integrá-los em `NotaFiscal`.
- [x] Definir a interface das operações fiscais. A leitura do arquivo já existe e a interpretação do XML fica para uma etapa posterior.

## Onde continuar

**Próxima sessão.** Usar o rascunho em `nota_fiscal.nfe.obj` para preencher uma nota com os grupos de `InfNFe` e confirmar com `add()`. Usar esse exemplo para começar o porte da leitura e da geração de XML.

- [x] Modelar `InfNFe` e seus grupos e integrar à `Nfe`.
- [x] Modelar `ProtNFe` e integrar à `Nfe` e à coleção de protocolos de `RetConsReciNFe`.
- [x] Modelar `InfNFeSupl` e integrar à `Nfe`.
- [x] Portar os tipos e as conversões de `convnf`.
- [ ] Portar a leitura e a geração de XML com exemplos locais.
- [ ] Implementar assinatura, validação e envio em homologação.

## Classes pendentes do CppNFe

### Configuração

- [ ] `Certificado`
- [ ] `ArquivosNF`
- [ ] `ConfigNFe`

### XML e URLs

- [ ] `XmlRead`
- [ ] `XmlWrite`
- [ ] `UrlNFe`

### Serviços web

- [ ] `WSNFeBase`
- [ ] `WSNFe`
- [ ] `WSStatus`
- [ ] `WSEvento`
- [ ] `WSConsultaProtocolo`
- [ ] `WSInutilizacao`
- [ ] `WSDistribuicao`

### Status e consulta

- [ ] `StatusServico`
- [ ] `RetConsStatServ`
- [ ] `ConsSitNFe`
- [ ] `RetCancNFe`
- [ ] `ProcEventoNFe`
- [ ] `RetConsSitNFe`

### Inutilização

- [ ] `InfInut`
- [ ] `RetInutNFe`
- [ ] `InutNFe`

### Distribuição DF-e

- [ ] `DistNSU`
- [ ] `ConsNSU`
- [ ] `ConsChNFe`
- [ ] `DistDFeInt`
- [ ] `ResNFe`
- [ ] `ResEvento`
- [ ] `DocZip`
- [ ] `LoteDistDFeInt`
- [ ] `RetDistDFeInt`
- [ ] `NFeDistribuicaoDFe`

### Modelos de eventos

- [ ] `AutXMLAtor`
- [ ] `ItemPedProrrog`
- [ ] `ItemRespPedido`
- [ ] `RespPedido`
- [ ] `RespCancPedido`
- [ ] `DestEPEC`
- [ ] `DetEvento`
- [ ] `InfEvento`
- [ ] `TEvento`
- [ ] `EstoqueEventoRTC`
- [ ] `ItemEventoRTC`
- [ ] `CreditoPresumidoEvento`
- [ ] `ItemCreditoPresumidoEvento`
- [ ] `PagamentoVinculadoEvento`
- [ ] `DetEventoRTC`

### Envio, retorno e cancelamento de eventos

- [ ] `CancNFe`
- [ ] `EnvEvento`
- [ ] `EventoNotaFiscal`
- [ ] `InfEventoRet`
- [ ] `RetEvento`
- [ ] `RetEnvEvento`
- [ ] `RetEventoCancNFe`
