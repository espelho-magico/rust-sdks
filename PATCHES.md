# O livekit_ffi.dll do Espelho Mágico

Este ramo (`espelho-ffi-0.19.0` do fork `espelho-magico/rust-sdks`) é o livekit-ffi 0.19.0 que o SDK C++
do LiveKit 1.15.0 traz no zip (rust-sdks `7c1db582`, libwebrtc `webrtc-a6e4448`, o M150), com três remendos. O
motor do Espelho Mágico (o app em Electron) usa o SDK C++ e troca o `livekit_ffi.dll` do zip por este; o
`cmake/baixar.cmake` do motor baixa o do release `livekit-ffi-0.19.0-espelho.N` e confere o SHA-256.

O ramo de antes, sobre o livekit-ffi 0.13.3 (SDK C++ 1.13.0), é o `espelho-ffi-0.13.3`.

| Release | O que tem |
|---|---|
| `espelho.1` | o remendo 1 |
| `espelho.2` | os remendos 1, 2 e 3 |

Todos valem só para o vídeo que já chega codificado (o `VideoEncoderBackend::PreEncoded`), menos os ajustes do
WebRTC (field trials), que valem para o processo inteiro. O FlexFEC continua desligado.

## 1. A estimativa por perda

`webrtc-sys/src/peer_connection_factory.cpp` liga o `WebRTC-Bwe-LossBasedBweV2` com
`Enabled:true,InstantUpperBoundLossOffset:0.08,InherentLossUpperBoundOffset:0.08`: os tetos pela perda só contam
a perda acima de 8% (o padrão é 5%). O resto fica no padrão deste libwebrtc, que já traz os valores que o Chrome
ligou no M137.

Com o padrão, 10% de perda aleatória (um Wi-Fi ruim) prende a estimativa em ~1,5 Mbps, mesmo com a internet
dando muito mais. Medido em 30/12/2026 com o motor (1080p30, nitidez), o LiveKit 1.14.1 num Linux local (WSL,
RTT de 1 ms) e o `netem` só no UDP do motor, 60 s por rodada. "Quem assiste" é o fps médio que chega:

| Rede | Motor com o 0.13.3-espelho.1 | Este, sem o remendo | Este |
|---|---|---|---|
| 10% de perda aleatória, enviado | 2,62 Mbps (5 rodadas) | 1,13 (1 rodada) | 2,53 (4 rodadas) |
| 10% de perda aleatória, quem assiste | 13 fps | 22 | 25 |
| Fila de 3 Mbps (60 pacotes), enviado | 2,48 Mbps | | 2,45 |
| Fila de 3 Mbps (8 pacotes), enviado | 1,40 Mbps | | 1,63 |

## 2. A cadeia de quadros

O codificador de passagem (`passthrough_video_encoder.cpp`) segura todos os quadros comuns depois de um que o
WebRTC jogou fora, até o próximo quadro-chave: sem o que faltou, os outros não decodificam. O motor manda no
máximo um quadro-chave por segundo a pedido da rede, então cada quebra custa até 1 s de imagem. Reproduzido com
dois motivos:

- **A janela de congestionamento.** Quando o retorno da rede atrasa uns 350 ms além do normal, o WebRTC joga fora
  de um em cada dois a um em cada N quadros (o `DropFrame`, ligado por padrão). Para um codificador comum é uma
  economia; para nós, a cadeia fica quebrada enquanto durar. Agora:
  `WebRTC-CongestionWindow` = `QueueSize:350,MinBitrate:30000,DropFrame:false`, que baixa a taxa pedida em vez de
  jogar quadros fora.
- **Dois ou mais quadros entregues juntos.** Depois de um engasgo da placa, o codificador devolve vários de uma
  vez, e a fila do WebRTC fica só com o último ("there is a newer frame in flight"). O mesmo acontece com o
  processador cheio. Agora a fonte (`video_track.cpp`) espera o quadro anterior sair da fila antes de entregar o
  próximo, até 200 ms (`webrtc-sys/include/livekit/espelho.h`). Quase sempre ele já saiu e não há espera.
- **O carimbo.** Dois quadros no mesmo milissegundo seriam descartados ("Same/old NTP timestamp"): o
  `TimestampAligner` não garante 1 ms entre eles. Agora garante. Lido no código, sem reproduzir à parte.

**No log:** as quebras que sobrarem saem em WARN no alvo `espelho`, com quantos quadros, por quê (com um mais novo
na fila, ou com o envio parado) e o tempo sem imagem nova, no máximo uma linha a cada 10 s. Para ver só elas:
`RUST_LOG=error,libwebrtc=off,espelho=warn`.

**No retorno ao motor:** a API do SDK C++ não muda. O bit 0 do `target_bitrate_bps` diz de onde veio o pedido de
quadro-chave: ímpar, a cadeia está quebrada (ninguém recebe imagem); par, foi quem assiste.

## 3. A estimativa que não voltava

Com a imagem parada, a live manda ~1 Mbps. Uma rajada de atraso derrubava a estimativa para perto disso, e nada a
fazia subir: quando a cena mexia, a live ficava presa embaixo.

- **A sondagem, os três ajustes juntos:** `WebRTC-VideoRateControl` = `alr_probing:true` (sonda a cada 5 s com a
  live mandando pouco), `WebRTC-Bwe-ProbingConfiguration` = `skip_if_est_larger_than_fraction_of_max:0.99` (para
  quando a estimativa chega ao máximo) e o teto da conexão, com `PeerConnection::set_bitrate`: o máximo da
  publicação e mais 10% (14,85 Mbps com os 13,5 do 1440p60; 18,15 com os 16,5 do 4K). Sem o teto as sondas param
  em 5 Mbps, e o resultado de uma sonda substitui a estimativa: visto no log, uma live que começava em 12 Mbps ia
  para 4,5 na primeira sonda.
- **A sonda de recuperação:** `WebRTC-BweRapidRecoveryExperiment` = `Enabled`. Vale com a live mandando muito,
  quando a sondagem de cima não age.
- **O piso da estimativa:** 300 kbps (o `min_bitrate` da camada), o mesmo do motor, que nunca pede menos ao
  codificador. Com ele, a volta de um sumiço de 6 s leva 1 s; sem ele, 2 e 3 s.
- **A taxa inicial:** até 6 Mbps. O `x-google-start-bitrate` vale de fato (o servidor devolve na resposta, e o
  libwebrtc escreve `BWE Setting start bitrate to: 12150 kbps`): toda conexão começava em 90% do máximo da
  publicação, 12 Mbps, também com uma internet de 3.

O código fica em `livekit/src/espelho.rs` e em `MakeEspelhoFieldTrials` (`peer_connection_factory.cpp`).

**Sem mídia nos primeiros segundos** (`allow_probe_without_media`): dá para ligar daqui, mas fica desligado. Com a
taxa inicial nova a live chega a 9 Mbps em 2 s, e em 1 rodada a sonda sem mídia ganhou 1 s só na estimativa.

## As medidas dos remendos 2 e 3

De 30 para 31/12/2026, contra o `espelho.1`, com o LiveKit 1.14.1 local (WSL) e ida e volta de 25 ms (`netem` na
subida de quem transmite). O publicador é sintético: H.264 de verdade, sem placa nem janela, 1080p60 a 9 Mbps, com
a conta de taxa do motor e a regra de resolução da 2.1.4. "Faltou" é o tempo sem imagem nova para quem assiste.

As travadas de 1 s, os começos, os 30% de perda e parte da tabela "um remendo de cada vez" (a janela e a sondagem)
saíram de uma compilação anterior, com a espera da entrega em 50 ms e não 200. As outras, da mesma versão do código
que está aqui; a parada, o sumiço, os engasgos, os 10% de perda e a fila foram conferidos de novo no DLL final, e
os 10 minutos e o motor de verdade só rodaram nele.

| Cena | Medida | `espelho.1` | Este | Rodadas |
|---|---|---|---|---|
| 1 min parada (1 Mbps), rampa de atraso, movimento | volta a 9 Mbps | não voltou em 45 s em 4 de 5; 9 s na outra | 2 s | 5 e 6 |
| | menor resolução | 360p em 4 de 5 | 1080p | |
| Sumiço de 6 s | estimativa acima de 10 Mbps | não voltou em 70 s | 1 s | 3 e 5 |
| A mesma rampa, internet de 10 Mbps, live no máximo | volta a 8 Mbps | 8 s nas duas | 2, 3, 3 e 36 s | 2 e 4 |
| 6 travadas de 1 s da rede, em 49 s | faltou | 24 s | 4 a 10 s | 1 e 3 |
| 30 engasgos do codificador (4 quadros juntos), em 31 s | faltou | 7,5 s, 21 quebras | 0,4 s, nenhuma | 2 e 3 |
| 10% de perda aleatória | enviado | 3,10 Mbps, 60 fps | 3,12 Mbps, 60 fps | 5 e 5 |
| Fila de 3 Mbps (75 KB) | ida e volta p50 / p90 | 28 / 68 ms | 27 / 46 ms | 5 e 5 |
| | enviado | 2,44 Mbps | 2,06 Mbps | |
| | buffer de quem assiste | 57 ms | 98 ms | |
| Corte em 3 Mbps (sem fila) | enviado | 2,58 Mbps | 2,63 Mbps | 3 e 3 |
| Começo numa internet de 3 Mbps | fila de envio | 1,3 a 1,4 s | 0,03 a 0,04 s | 2 e 2 |
| Começo numa internet boa | chega a 8 Mbps | 10 s | 2 s | 2 e 2 |
| Internet boa, 10 min no máximo | menor taxa pedida | 13,5 Mbps | 13,5 Mbps | 1 e 2 |
| Internet boa, 10 min parada (1,5 Mbps) | taxa pedida | 5,7 Mbps o tempo todo | 13,5 Mbps o tempo todo | 1 e 2 |

Nos 10 minutos de internet boa não houve sonda nenhuma: a estimativa já estava no máximo, e o
`skip_if_est_larger_than_fraction_of_max` para a sondagem. Com 12 sondas em 1 min na fila de 3 Mbps, a ida e volta
ficou em 25 / 26 ms.

**Com o motor de verdade** (a 2.2.0 compilada em 31/12 às 00:16, NVENC, 1080p60, só o DLL trocado). O tempo é o de
voltar a mandar 7,5 Mbps ou mais:

| Cena | `espelho.1` | Este | Rodadas |
|---|---|---|---|
| Sumiço de 6 s | 7, 10 e 37 s (na última, desceu a 720p) | 4, 3 e 2 s, sem sair de 1080p | 3 e 3 |
| Parada, rampa, movimento | não voltou em 45 s nas duas, 720p a 5,3 Mbps | 2 e 1 s, sem sair de 1080p | 2 e 2 |

**O que piorou ou pede atenção:**
- **O sumiço, no motor.** Agora a taxa pedida vai a 300 kbps no primeiro segundo do sumiço, e o codificador não chega
  lá em 1080p. Este DLL precisa do motor que não conta os quadros pulados nesse tempo (o `kQuaseNada` do `rede.h`):
  sem isso, em 2 de 2 rodadas a live desceu a 720p e levou 29 e 30 s para voltar.
- **A fila de 3 Mbps.** O buffer de quem assiste ficou ~40 ms maior, e em 2 de 5 rodadas a regra de resolução da
  2.1.4 parou em 360p (por isso a média enviada menor). O buffer vem com o pacote da sondagem (sem ele, 44 e
  55 ms), mas não parece vir das sondas em si: em 2 das 3 rodadas conferidas houve uma só. Provável, sem prova: os
  quadros-chave maiores de antes do aperto, com a live na taxa cheia.
- **A internet que piora com a imagem parada.** A estimativa fica no valor antigo até a cena mexer. Já era assim
  (5,6 Mbps numa rede que caiu para 3); agora o valor antigo é mais alto (13,5).
- **30% de perda** continua ruim nos dois: a estimativa vai ao piso e chegam de 11 a 23 fps. Não é um caso que estes
  remendos resolvam.

**Um remendo de cada vez** (este DLL com um deles desligado):

| Sem | Cena | Efeito |
|---|---|---|
| a janela (`ESPELHO_JANELA=padrao`) | travadas de 1 s | faltou 26 e 27 s, 18 e 21 quebras |
| janela nenhuma (`MinBitrate:30000`, sem `QueueSize`) | travadas de 1 s | faltou 13 s nas duas, 6 pedidos de quem assiste em cada |
| a sondagem (`ESPELHO_SONDA=padrao`) | sumiço de 6 s | a estimativa parou em 4,1 Mbps (1 rodada) |
| a recuperação (`ESPELHO_RECUPERACAO=padrao`) | rampa, internet de 10 Mbps | não voltou a 8 Mbps em 40 s e desceu a 720p, em 4 de 4 |
| o piso (`ESPELHO_PISO=padrao`) | sumiço de 6 s | 10 Mbps em 2 e 3 s, e não em 1 |

As cenas estão em `C:\dev\sonda-teste\banco` no PC do projeto (`cena.mjs`, `cenas.mjs`, `rede.sh`, `motor.mjs`).

## As variáveis dos testes

`padrao` volta ao que o LiveKit faz.

| Variável | O que troca | Sem ela |
|---|---|---|
| `ESPELHO_BWE_PERDA` | o valor do `WebRTC-Bwe-LossBasedBweV2` | os dois offsets de 8% |
| `ESPELHO_SONDA` | a sondagem e o teto da conexão (só `padrao`) | ligados |
| `ESPELHO_RECUPERACAO` | a sonda de recuperação (só `padrao`) | ligada |
| `ESPELHO_JANELA` | a janela de congestionamento (só `padrao`) | sem jogar quadros fora |
| `ESPELHO_ENTREGA` | a entrega um a um e o carimbo (só `padrao`) | ligados |
| `ESPELHO_PISO` | o piso, em kbps | 300 |
| `ESPELHO_INICIO` | o limite da taxa inicial, em kbps | 6000 |
| `ESPELHO_SONDA_SEM_MIDIA` | `1` liga a sonda sem mídia | desligada |
| `ESPELHO_AJUSTES` | field trials do WebRTC, `Chave/valor/Chave/valor/`, na frente dos daqui | nenhum |

## Compilar

No Windows x64, com o Visual Studio 2022 (C++), o Rust estável, o `protoc` e o `libclang.dll` (do LLVM):

```
git submodule update --init --recursive
set PROTOC=C:\caminho\protoc.exe
set LIBCLANG_PATH=C:\caminho\llvm\bin
cargo build --package livekit-ffi --release
```

O libwebrtc vem já compilado (o `webrtc-sys-build` baixa o `webrtc-a6e4448`). Sai em
`target/release/livekit_ffi.dll`.
