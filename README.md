# ARA 803 — Música Generativa

![Demonstração da caixa de música](assets/demo.gif)

<img src="assets/logo.svg" width="96" align="left" alt="Logo do ARA 803">

**Composição assistida, do riff à mixagem — na sua máquina.**

Um compositor generativo determinístico em Rust (só stdlib, sem crates):
escalas maior e menor, progressões de acordes em qualquer tom com
análise de graus e funções, melodia por passeio aleatório na escala com
semente, linha de baixo raiz/quinta e bateria — exportando **MIDI**
(SMF escrito byte a byte) e **WAV** sintetizado. A mesma semente sempre
perfura o mesmo rolo: nada de nuvem, conta ou telemetria.

![Caixa de música do ARA 803 com o rolo da demo](assets/print.png)

## O que ele compõe

- **Progressões** em algarismos romanos (`I-V-vi-IV`, `ii-V-I`,
  `i-iv-V-i`…): a caixa do numeral diz a qualidade (vi = menor, vii° =
  diminuto) e cada acorde ganha nome, tríade e função (tônica,
  dominante, subdominante, relativa menor…).
- **Melodia** por passeio na escala do tom (PRNG xorshift64 próprio),
  com pausas, notas longas e velocidades variadas — sempre dentro da
  escala, sempre repetível pela semente.
- **Harmonia**: um acorde sustentado por compasso, **baixo** na raiz e
  na quinta, **bateria** com bumbo nos tempos 1/3, caixa em 2/4 e
  chimbal em colcheias (canal MIDI 10).
- **Exportação**: MIDI formato 0 (480 PPQ, andamento, 4/4, programas de
  piano/cordas/baixo) e WAV PCM 16 bits a 22.050 Hz sintetizado com
  seno + harmônicos e envelope.

## Exemplos reais (demo offline, valores conferidos)

`./bin/ara803 demo` compõe em C maior, semente 42, 96 BPM, 4 compassos:

| | |
|---|---|
| Progressão | I = **C** (tônica) → V = **G** (dominante) → vi = **Am** (relativa menor) → IV = **F** (subdominante) |
| Duração | **10,0 s** |
| Eventos | **99** no total — melodia 27, acordes 12, baixo 12, bateria 48 |
| Melodia | D5 F5 D5 F5 F5 E5 D5 E5 C5 E5 G5 F5 D5 C5 C5 C5 C5 D5 E5 D5 C5 E5 D5 C5 D5 F5 D5 |
| MIDI da demo | `exemplo/demo.mid`, **866 bytes** |

A mesma progressão em G (`acordes --tom G`) vira **G – D – Em – C**, com
tríades G4-B4-D5, D4-F#4-A4, E4-G4-B4 e C4-E4-G4. Em lá menor
(`compor --tom Am --semente 7 --progressao i-iv-V-i`): Am – Dm – E – Am,
94 eventos.

![Piano-roll da composição demo](assets/grafico.svg)

## Como rodar

Só Rust estável — nenhuma crate externa é baixada.

```bash
./bin/ara803 demo                                    # demonstração determinística
./bin/ara803 demo --json                             # idem, em JSON
./bin/ara803 acordes --tom G                         # analisa a progressão em G
./bin/ara803 acordes --tom Am --progressao i-iv-V-i
./bin/ara803 compor --tom C --semente 42 --midi saida.mid --wav saida.wav
./bin/ara803 compor --tom Em --semente 7 --bpm 120 --compassos 8 \
             --progressao vi-IV-I-V --midi riff.mid
./bin/ara803 grafico                                 # regera assets/grafico.svg
./bin/ara803 serve                                   # http://127.0.0.1:8030
```

## Interface web

Em `http://127.0.0.1:8030` (só localhost) fica a **caixa de música** de
madeira: rolo de latão perfurado com um furo por nota da composição,
linha de leitura dourada, pente de aço cujos dentes vibram na melodia e
manivela que gira enquanto toca (WebAudio do seu navegador). Dá para
trocar tom, progressão, semente e andamento e compor um rolo novo na
hora.

## API JSON

| Rota | O que faz |
|---|---|
| `GET /api/health` | saúde do agente |
| `GET /api/demo` | composição demo completa (acordes + eventos) |
| `POST /api/compor` | `{tom, progressao, semente, bpm, compassos}` → composição |

## Testes

```bash
make test    # 13 testes: tons, escalas, progressões, demo, MIDI, WAV, servidor
make check   # testes + gráfico byte a byte
```

## Privacidade

Tudo local: sem rede, sem CDN, sem fonte externa. A composição é
determinística e offline — a semente é sua partitura.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
