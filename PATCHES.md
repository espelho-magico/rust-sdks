# Remendos do Espelho Mágico

Este é o fork `espelho-magico/rust-sdks` (https://github.com/espelho-magico/rust-sdks), ramo `espelho`,
e quem usa aponta o `[patch.crates-io]` para ele por `rev`. A base é a tag `livekit/v0.12.1` (d3946c22), que tem as mesmas versões do crates.io:
`livekit` 0.12.1, `libwebrtc` 0.4.2, `webrtc-sys` 0.3.55, `webrtc-sys-build` 0.3.21, `livekit-api`
0.11.0, `livekit-protocol` 0.9.0 e os outros do workspace. Por isso o `[patch.crates-io]` de quem usa
pega direto.

Cada remendo é um commit com o link do PR de cima. Quando o PR de lá entrar numa versão, o nosso sai.
O plano do app (PLANO.md do `app-rust`, seção 5.9) lista os três remendos; aqui estão os que já entraram.

O código dos remendos fica em inglês, como o resto do repositório, para voltar para cima sem tradução.

| # | Remendo | De onde veio | Commit aqui |
|---|---|---|---|
| 3 | Decodificador de passagem | [livekit/rust-sdks#1515](https://github.com/livekit/rust-sdks/pull/1515) (issue #1514), `refs/pull/1515/head` em f9a4ee1d | "Remendo 3: decodificador de passagem" |
| 3b | O `Room` usa a fábrica de passagem | Nosso (o PR não liga a fábrica ao `Room`; um comentário no PR pede isso) | "Remendo 3b: o Room escolhe o decodificador" |
| 3c | `set_configuration` mantém o pre-render da criação | Nosso: corrige o PR (sem isto, o `Room` com a passagem não conecta); vale levar para o #1515 | "Remendo 3c: set_configuration mantém o pre-render da criação" |
| 4 | Os nomes do `totalFreezesDuration` e do `totalPausesDuration` nas estatísticas | Nosso (achado na P1 do app, 02/12/2026); um PR para cima depois | "Remendo 4: os nomes do totalFreezesDuration e do totalPausesDuration" |

## 3. Decodificador de passagem (PR #1515)

**O que faz.** Uma fábrica de `PeerConnection` criada com `VideoDecoderBackend::PassThrough` não
decodifica o vídeo recebido: cada quadro (access unit) chega ao Rust como veio, em Annex B com código
de início de 4 bytes, com o timestamp RTP, depois do buffer de atraso, do NACK e da lógica de
quadro-chave do libwebrtc. É por ele que o app decodifica o H.264 na placa com o Media Foundation.

- `webrtc-sys`: `PassthroughVideoDecoder` e a fábrica dele, `VideoDecoderFactory(VideoDecoderBackend)`,
  `RtcConfiguration::prerenderer_smoothing` (desligado por padrão numa fábrica de passagem, porque a
  fila de exibição descarta quadros, e cada quadro descartado quebraria a cadeia de referências) e
  `VideoTrack::request_keyframe`.
- `libwebrtc`: `PeerConnectionFactory::with_video_decoder_backend`, `NativeEncodedVideoStream` e
  `ReceivedEncodedFrame` (codec, tipo, tamanho, RTP, NTP, `after_gap`, o payload sem cópia e
  `request_keyframe()`), e `RtcVideoTrack::request_keyframe()`.

**Como entrou.** `git merge --squash` do `refs/pull/1515/head` (os 10 commits do PR, de 11 a 13/10/2026,
sobre a base 49b3ebe9) em cima da 0.12.1, que tem 88 commits a mais. Dois conflitos:
- `webrtc-sys/src/peer_connection_factory.cpp`: em cima, o #1699 trocou `std::runtime_error` por
  `BridgeException` (com `_HAS_EXCEPTIONS=0`, o MSVC guardava só o ponteiro da mensagem). Ficou a
  configuração do PR com o `BridgeException`. O código novo do PR não lança exceção nenhuma.
- `libwebrtc/src/native/peer_connection_factory.rs`: os dois lados puseram testes no mesmo lugar; ficaram
  os dois.

Os outros arquivos que o PR mexe não mudaram em cima desde a base dele.

Dois ajustes no mesmo commit, para a 0.12.1 e para o Windows (o PR só rodou no Linux e no macOS):
- **Teste:** desde o #1610, `OfferOptions::offer_to_receive_video` é `Option<bool>`; o teste de ida e volta
  do PR passa `Some(true)`.
- **Link no MSVC:** a ponte cxx dos testes do decodificador (`webrtc-sys/src/passthrough_video_decoder.rs`)
  saiu de baixo do `#[cfg(test)]`. O `build.rs` gera e compila o lado C++ de toda ponte (e define
  `LIVEKIT_TEST`) em qualquer perfil, e o `Vec<DecodeForTest>` precisa da cola que só o lado Rust gera. No
  build normal do Windows, o link falhava (LNK2019 em `cxxbridge1$rust_vec$livekit_ffi$DecodeForTest$*`).

No Windows, os testes de unidade do `webrtc-sys`, do `libwebrtc` e do `livekit` passam todos (182, com os de
ida e volta do PR), com `cargo test -p webrtc-sys -p libwebrtc -p livekit --lib -- --test-threads=1`.

## 3b. O `Room` escolhe o decodificador

**Por quê.** O PR cria a fábrica de passagem, mas o `Room` do crate `livekit` usa a fábrica do
`LkRuntime`, que é sempre a padrão (`with_options(zero_playout_delay, true)`, com o WARP). Sem isto, a
passagem só funcionaria com uma `PeerConnection` montada à mão.

**O que mudou** (no mesmo molde do `enable_zero_playout_delay()` que já existe):
- `webrtc-sys`: `create_peer_connection_factory_with_options_and_video_decoder_backend(zero_playout_delay,
  enable_warp, backend)`, porque o construtor do PR liga a passagem, mas sem o WARP e sem o atraso zero.
- `libwebrtc`: `PeerConnectionFactory::with_options_and_video_decoder_backend(...)`.
- `livekit`: `livekit::webrtc::set_video_decoder_backend(VideoDecoderBackend) -> Result<(),
  VideoDecoderBackendLockedError>`. Vale para a fábrica do runtime compartilhado, então é chamado antes de
  conectar a sala ou criar uma trilha local. Repetir o mesmo valor pode; trocar com o runtime vivo dá
  erro.

**Como usar:**
```rust
livekit::webrtc::set_video_decoder_backend(VideoDecoderBackend::PassThrough)?;
livekit::webrtc::enable_zero_playout_delay()?;
let (room, eventos) = Room::connect(url, ingresso, opcoes).await?;
// ao assinar: RoomEvent::TrackSubscribed { track: RemoteTrack::Video(v), .. }
let mut fluxo = NativeEncodedVideoStream::new(v.rtc_track(), NativeEncodedVideoStreamOptions::default());
while let Some(quadro) = fluxo.next().await { /* quadro.payload(): Annex B */ }
```

**O cuidado:** com a passagem ligada, nenhuma trilha de vídeo do processo é decodificada pelo SDK (a
escolha é por fábrica, e o runtime tem uma só). Um `NativeVideoStream` numa trilha assim recebe quadros
pretos. A reserva de decodificar pelo processador (PLANO.md, seção 4.4) fica no app, não no SDK.

## A cópia de trabalho

- **O submódulo do protocolo:** o `livekit-protocol` lê arquivos do submódulo `livekit-protocol/protocol`
  (`include_str!`). Sem ele, o build pelo `[patch]` falha. `git submodule update --init
  livekit-protocol/protocol` traz o commit que a tag fixa (c6a16489 na 0.12.1), igual ao que vai no
  pacote do crates.io.
- **Fins de linha:** a cópia usa `core.autocrlf=false` (também no submódulo), para os arquivos ficarem
  byte a byte iguais aos do crates.io.
- **Quem usa:** a prova `app-rust/provas/p1-passagem`, com `[patch.crates-io]` apontando para cá em todos
  os crates do workspace que o `livekit` puxa (para não haver duas cópias do mesmo crate).

## 3c. `set_configuration` mantém o pre-render da criação

**O problema.** O PR desliga o pre-render smoothing ao criar a `PeerConnection` numa fábrica de passagem e
diz que o `SetConfiguration` mantém a configuração de mídia da criação. Não mantém: o `ApplyConfiguration`
do libwebrtc parte da configuração atual, copia só os campos que podem mudar e recusa uma configuração nova
que difira dela no resto (`INVALID_MODIFICATION`). O `livekit` chama `set_configuration` ao entrar na sala,
com `prerenderer_smoothing: None` (o padrão, ligado), e o `Room` com a passagem não conectava ("engine:
internal webrtc failure").

**A correção** (`webrtc-sys/src/peer_connection.cpp`): no `set_configuration`, sem valor quer dizer "manter
o atual". Um valor explícito diferente do da criação continua recusado pelo libwebrtc.

## O que a prova mostrou (02/12/2026)

`app-rust/provas/p1-passagem`, 60 s de 1080p60 H.264 do `espelho-teste-codificador` (NVENC) no servidor
próprio: 3.583 quadros, todos entregues (nenhum buraco), `decoder_implementation` "LiveKit encoded
passthrough", os dois pedidos de quadro-chave atendidos em 80 e 100 ms. Os detalhes estão no relatório da
prova. Do que a API entrega, `timestamp_us` vem 0 (com o atraso zero) e `ntp_time_ms` vem `None` (conexão só
de recebimento): o relógio que vale é o `rtp_timestamp`.

## Como refazer sobre uma base nova

1. `git fetch origin --tags` e um ramo novo na tag nova do `livekit`.
2. `git fetch origin refs/pull/1515/head:pr-1515` e `git merge --squash pr-1515` (ou, se o PR já entrou,
   nada a fazer no 3).
3. `git cherry-pick` do 3b e do 3c (o 3c sai quando o PR corrigir o `set_configuration`).
4. Conferir que as versões batem com as do crates.io (os `Cargo.toml` do workspace) e rodar as provas
   P1 a P5 de novo.

## 4. Os nomes do `totalFreezesDuration` e do `totalPausesDuration`

**O que faz.** O `InboundRtpStreamStats` lê os campos pelo camelCase do nome (`total_freeze_duration`
vira `totalFreezeDuration`), mas o libwebrtc, como a especificação do W3C, escreve no plural:
`totalFreezesDuration` e `totalPausesDuration`. Sem o `#[serde(rename)]`, os dois saem sempre 0. O
`livekit-telemetry` deste mesmo repositório já lê os nomes certos. Um teste em `libwebrtc/src/stats.rs`
confere os dois.

**Por que importa:** a régua da P1 do app mede o tempo das travadas por esse campo.
