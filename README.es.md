# ARA 1487 · Línea de Tiempo del Vuelo Espacial Tripulado

[English](README.md) · [Português](README.pt-BR.md) · **Español**

![ARA 1487 demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1487 logo" width="96" align="left">

**De la única órbita de Gagarin a las tripulaciones comerciales — la cinta del vuelo espacial tripulado, con los intervalos medidos.**

Hitos del vuelo espacial tripulado con los años entre ellos: amplitud, mayor intervalo, década más activa y franjas de era. Todo se ejecuta en tu máquina: sin cuenta, sin telemetría, sin red externa, sin CDN. Tu JSON nunca sale de la computadora.

<br clear="left">

![Cinta de cápsulas tripuladas — desplázate de lado por las décadas](assets/print.png)

## Qué hace

- Orden cronológico con el intervalo en años antes de cada hito y el mayor período de silencio.
- Franjas de era (pionera 1961–1972, estaciones y transbordador 1973–1999, ISS y comercial 2000+) e hitos por década.
- Amplitud total en años y la década más activa, desde los hitos que indiques.
- **Cinta de cápsulas tripuladas — desplázate de lado por las décadas** — dark premium dashboard, complete interface in English (default), Portuguese and Spanish with a visible EN/PT/ES selector and the preference saved in `localStorage`.

![Gráfico generado por el propio agente](assets/grafico.svg)

## Ejemplo real (demostración determinista)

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

Un arreglo de hitos o `{"milestones":[...]}`; cada uno necesita `year` y `title`; `crew` opcional.

```console
$ ./bin/ara1487 timeline exemplo/milestones.json
$ ./bin/ara1487 timeline exemplo/milestones.json --json
```

## Cómo ejecutarlo

```console
$ make check
$ ./bin/ara1487 serve   # http://127.0.0.1:14870
```

Cero dependencias (solo biblioteca estándar de Rust). El servidor escucha únicamente en `127.0.0.1:14870`.

## API (solo local)

`GET /api/health` → `{"ok":true,"agente":"ara1487","porta":14870}` · `GET /api/demo` → JSON del análisis de demostración · `POST /api/timeline` con tu JSON → JSON del análisis · `GET /` → página trilingüe (inglés por defecto, selector EN/PT/ES, preferencia guardada).

## Pruebas

`make check` ejecuta la suite completa (núcleo, servidor y comprobaciones trilingües: diccionarios EN/PT/ES con claves idénticas, selector de idioma con preferencia guardada y los tres README enlazados), regenera `assets/grafico.svg` y lo compara byte a byte, y ejecuta la demostración y el archivo de ejemplo.

## Privacidad

Todo se ejecuta en tu máquina: sin cuenta, sin telemetría, sin red externa, sin CDN. Tu JSON nunca sale de la computadora.

## Límites honestos

La demostración incluida es un conjunto pequeño, fijo e ilustrativo (año de referencia 2026), no un registro completo ni oficial; las fechas y banderas están simplificadas para aprender y comparar. Verifica los detalles operativos o históricos con las agencias y fuentes primarias.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
