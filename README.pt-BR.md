# ARA 1487 · Linha do Tempo do Voo Espacial Tripulado

[English](README.md) · **Português** · [Español](README.es.md)

![ARA 1487 demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1487 logo" width="96" align="left">

**Da órbita única de Gagarin às tripulações comerciais — a fita do voo espacial tripulado, com os intervalos medidos.**

Marcos do voo espacial tripulado com os anos entre eles: amplitude, maior intervalo, década mais ativa e faixas de era. Tudo roda na sua máquina: sem conta, sem telemetria, sem rede externa, sem CDN. Seu JSON nunca sai do computador.

<br clear="left">

![Fita de cápsulas tripuladas — role de lado pelas décadas](assets/print.png)

## O que faz

- Ordenação cronológica com o intervalo em anos antes de cada marco e o maior período de silêncio.
- Faixas de era (pioneira 1961–1972, estações e ônibus espacial 1973–1999, ISS e comercial 2000+) e marcos por década.
- Amplitude total em anos e a década mais ativa, a partir dos marcos que você informar.
- **Fita de cápsulas tripuladas — role de lado pelas décadas** — dark premium dashboard, complete interface in English (default), Portuguese and Spanish with a visible EN/PT/ES selector and the preference saved in `localStorage`.

![Gráfico gerado pelo próprio agente](assets/grafico.svg)

## Exemplo real (demonstração determinística)

```console
$ ./bin/ara1487 demo
ARA 1487 Human Spaceflight Timeline — demo (fixed illustrative set, 2026)
10 milestones · span 63 years (1961–2024) · longest gap 17 years after STS-1, first Space Shuttle flight · busiest decade 1960s (4)
  1961  (+0y)  crew 1  [pioneer]  Yuri Gagarin, first human in space (Vostok 1)
  1963  (+2y)  crew 1  [pioneer]  Valentina Tereshkova, first woman in space
  1965  (+2y)  crew 2  [pioneer]  Alexei Leonov, first spacewalk
  1969  (+4y)  crew 3  [pioneer]  Apollo 11, first Moon landing
  1971  (+2y)  crew 3  [pioneer]  Salyut 1, first space station
  1981  (+10y)  crew 2  [stations & shuttle]  STS-1, first Space Shuttle flight
  1998  (+17y)  crew 0  [stations & shuttle]  ISS first module (Zarya) launched
  2003  (+5y)  crew 1  [ISS & commercial]  Shenzhou 5, China crewed flight
  2020  (+17y)  crew 2  [ISS & commercial]  Crew Dragon Demo-2, commercial crew
  2024  (+4y)  crew 4  [ISS & commercial]  Polaris Dawn, first commercial spacewalk
```

Um array de marcos ou `{"milestones":[...]}`; cada um precisa de `year` e `title`; `crew` opcional.

```console
$ ./bin/ara1487 timeline exemplo/milestones.json
$ ./bin/ara1487 timeline exemplo/milestones.json --json
```

## Como rodar

```console
$ make check
$ ./bin/ara1487 serve   # http://127.0.0.1:14870
```

Zero dependências (só biblioteca padrão de Rust). O servidor escuta apenas em `127.0.0.1:14870`.

## API (só local)

`GET /api/health` → `{"ok":true,"agente":"ara1487","porta":14870}` · `GET /api/demo` → JSON da análise de demonstração · `POST /api/timeline` com seu JSON → JSON da análise · `GET /` → página trilíngue (inglês padrão, seletor EN/PT/ES, preferência salva).

## Testes

`make check` roda a suíte completa (núcleo, servidor e checagens trilíngues: dicionários EN/PT/ES com chaves idênticas, seletor de idioma com preferência salva e os três READMEs linkados), regenera `assets/grafico.svg` e compara byte a byte, e roda a demonstração e o arquivo de exemplo.

## Privacidade

Tudo roda na sua máquina: sem conta, sem telemetria, sem rede externa, sem CDN. Seu JSON nunca sai do computador.

## Limites honestos

A demonstração incluída é um conjunto pequeno, fixo e ilustrativo (ano de referência 2026), não um registro completo ou oficial; datas e bandeiras são simplificadas para aprendizado e comparação. Confira detalhes operacionais ou históricos com as agências e fontes primárias.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
