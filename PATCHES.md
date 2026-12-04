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
| 1 | Estéreo: `TF_STEREO` na trilha de 2 canais, e o `stereo=1` na resposta de quem assiste nas duas conexões | [livekit/rust-sdks#1023](https://github.com/livekit/rust-sdks/pull/1023) (a marca; o #1330 faz o mesmo por opção), mais o que o SDK em JavaScript faz na resposta | "Remendo 1: o estéreo (TF_STEREO e o stereo=1 na resposta)" |
| 2 | Sem porta TCP escutando (`set_allow_tcp_listen(false)`) | Nosso, como o Chromium faz (`P2PPortAllocator`); um PR para cima depois, como opção | "Remendo 2: o alocador de portas não escuta TCP" |
| 3 | Decodificador de passagem | [livekit/rust-sdks#1515](https://github.com/livekit/rust-sdks/pull/1515) (issue #1514), `refs/pull/1515/head` em f9a4ee1d | "Remendo 3: decodificador de passagem" |
| 3b | O `Room` usa a fábrica de passagem | Nosso (o PR não liga a fábrica ao `Room`; um comentário no PR pede isso) | "Remendo 3b: o Room escolhe o decodificador" |
| 3c | `set_configuration` mantém o pre-render da criação | Nosso: corrige o PR (sem isto, o `Room` com a passagem não conecta); vale levar para o #1515 | "Remendo 3c: set_configuration mantém o pre-render da criação" |
| 4 | Os nomes do `totalFreezesDuration` e do `totalPausesDuration` nas estatísticas | Nosso (achado na P1 do app, 02/12/2026); um PR para cima depois | "Remendo 4: os nomes do totalFreezesDuration e do totalPausesDuration" |
| 5 | O erro da assinatura: o `SubscriptionResponse` do servidor vira o `RoomEvent::TrackSubscriptionFailed`, com o motivo | Nosso (a F3.1 do app, 04/12/2026), como o `handleSubscriptionError` do SDK em JavaScript; um PR para cima depois | "Remendo 5: o SubscriptionResponse vira o TrackSubscriptionFailed" |

## 1. O estéreo (PR #1023)

**O problema.** O SDK nunca marca uma trilha de som com `TF_STEREO`. O servidor decide o estéreo por
essa marca (o `configurePublisherAnswer` e o `configureSenderAudio` do livekit-server, como o PR #1330
mostra):
- sem ela, a resposta para quem publica vem sem `stereo=1`, e o codificador Opus pode juntar os canais;
- e a oferta para quem assiste vem sem `sprop-stereo=1`, e quem espera essa marca para pedir estéreo
  decodifica mono, com a esquerda igual à direita.

A P8 do app (02/12/2026) viu isso no motor de hoje: a trilha dele sai `stereo: false`, e um ouvinte nas
duas conexões ouve mono.

**O que mudou** (duas partes, no crate `livekit`):
- **Quem publica** (`prepare_publish`, em `local_participant.rs`): uma trilha de som com a fonte em 2
  canais leva `TF_STEREO` nos `audio_features` e o `stereo` (o campo antigo, para servidores velhos),
  como o SDK em JavaScript faz e como o PR #1023 propõe. Vale também quando a trilha é publicada de novo
  numa reconexão completa, porque o `rtc_session.rs` usa a mesma função.
- **Quem assiste nas duas conexões** (`create_anwser`, em `peer_transport.rs`): o servidor oferece, e a
  resposta do libwebrtc nunca pede estéreo. O `munge_stereo_for_answer` põe `stereo=1` no Opus de cada
  seção de som cuja seção na oferta (pelo `mid`) traz `sprop-stereo=1`, como o `ensureAudioNackAndStereo`
  do SDK em JavaScript. Uma resposta que já diz `stereo=` fica como está. Numa conexão só, nada muda: lá
  quem assiste oferece, e a oferta já leva `stereo=1` em todo Opus.

**Os testes** (`cargo test -p livekit --lib`): a trilha de 2 canais sai com `TF_STEREO` e `stereo`, e a de
1 canal sem; a resposta ganha `stereo=1` só na seção certa, uma vez, sem mexer no `red`; e as duas mudanças
da resposta (o NACK e o estéreo) andam juntas.

**O que a P9 do app mediu** (02/12/2026, `app-rust/provas/p9-publicar`, o tom de 440 Hz só na esquerda e
660 Hz só na direita, publicado pelo `livekit` em Rust):
- **Sem o remendo:** o servidor diz `stereo: false`, e os 5 ouvintes (3 do Chromium e 2 em Rust) ouvem
  mono, a média dos dois canais. Até o que força `stereo=1` na própria resposta: o Opus de quem publica sai
  mono. No motor C++ de hoje (o `livekit_ffi` 0.13.3, a P8), o Opus saía estéreo mesmo sem a marca.
- **Com o remendo:** `stereo: true` e `[TF_STEREO, TF_NO_DTX]` no servidor, e os 5 ouvem estéreo, com 59 a
  65 dB de separação em 440 Hz e 88 dB em 660 Hz.
- **A resposta nas duas conexões:** um ouvinte em Rust compilado sem o remendo ouve a trilha estéreo em
  estéreo numa conexão e em mono nas duas; o com o remendo ouve estéreo nas duas.

Os detalhes estão em `app-rust/provas/p9-publicar/RESULTADOS-P9.md`.

**Quando sai:** quando o #1023 ou o #1330 entrar numa versão. O pedaço da resposta vira um PR nosso, se
eles não o fizerem junto (pede o OK do dono: é público).

## 2. Sem porta TCP escutando

**O problema.** O alocador de portas padrão do libwebrtc abre, em cada rede, uma porta TCP escutando (o
candidato `tcptype passive` do ICE-TCP). No Windows, o primeiro `listen()` de um programa faz o Firewall
perguntar se ele pode receber conexões, no meio da live. Ninguém se conecta a um cliente: só o servidor
recebe. O motor C++ de hoje troca o `listen` dentro do `livekit_ffi.dll` (`sem_portas_de_entrada`, no
`main.cpp` do motor); este remendo faz o mesmo no SDK, sem mexer na tabela de importação.

**A correção** (`webrtc-sys`, como o Chromium, cujo `P2PPortAllocator` chama `set_allow_tcp_listen(false)`):
- `PeerConnectionFactory` cria o `BasicNetworkManager` e o `BasicPacketSocketFactory` que o contexto da
  fábrica criaria sozinho, entrega os dois a ele (que fica dono) e guarda os ponteiros.
- `create_peer_connection` monta, para cada conexão, um `BasicPortAllocator` sobre eles, com
  `set_allow_tcp_listen(false)`, e o passa em `PeerConnectionDependencies::allocator`. O resto é o que o
  `CreatePeerConnectionOrError` faz com o alocador padrão e pula quando recebe um: `SetPortRange` e
  `set_flags` da configuração (as flags do `InitializePortAllocator_n` valem para os dois).
- Os candidatos TCP continuam, só ativos (porta 9, RFC 6544): o ICE-TCP de saída até o servidor e o TURN
  por TCP e TLS seguem iguais.
- **O registro:** a configuração do ICE que vai ao WebRTC sai no log (INFO do libwebrtc, que chega como
  `debug` no alvo `libwebrtc`), com o tipo de transporte e as URLs, nunca o usuário nem a credencial:
  `PeerConnectionFactory::create_peer_connection: ICE transport type all, 2 ICE servers [...], TCP listen off`
  e `PeerConnection::set_configuration: ...`.

**O teste:** `libwebrtc/src/peer_connection.rs`, `tcp_candidates_never_listen`: uma conexão sozinha junta
os candidatos e nenhum TCP pode ser `tcptype passive`. Antes do remendo, ele falha (um `tcptype passive`
na porta 54841). Os 184 testes de unidade do `webrtc-sys`, do `libwebrtc` e do `livekit` passam no Windows.

**O que a prova mostrou** (`app-rust/provas/p4-rede`, 02/12/2026): sem o remendo, cada processo deixa 5
portas TCP escutando (uma por rede) sempre que o WebRTC chega à fase do TCP: no relay em UDP, no relay em
TLS, no ICE-TCP e numa conexão sem servidor. Num direto em que o UDP conecta em menos de uns 100 ms, a fase
nem começa, e a porta não abre: é uma corrida, e por isso o aviso aparece só às vezes. Com o remendo, 0
portas escutando em todos os caminhos, e os quatro conectam e levam vídeo (direto em UDP, ICE-TCP de saída
até a 7881, relay em UDP e relay em TLS na 443).

**Como refazer sobre uma base nova:** `git cherry-pick` deste commit. Ele só entra em conflito se o
`create_peer_connection` ou o `Initialize` do `webrtc-sys` mudarem em cima, ou se o
`CreatePeerConnectionOrError` do libwebrtc passar a fazer mais coisa com o alocador padrão (conferir no
`pc/peer_connection_factory.cc` da versão nova).

**Para cima:** como PR, o certo é uma opção (`RtcConfiguration`, ou na fábrica), com o padrão de hoje.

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

## 5. O erro da assinatura (`SubscriptionResponse`)

**O problema.** Quando o servidor não consegue assinar uma trilha para o cliente, ele responde com o
`SubscriptionResponse`, com o motivo: `SE_CODEC_UNSUPPORTED` (o cliente não recebe o codec), `SE_TRACK_NOTFOUND`
(a trilha não existe mais no servidor, depois de 1 min tentando: o `notFoundTimeout` do livekit-server) ou
`SE_UNKNOWN`. O SDK em Rust caía no `_ => {}` do `on_signal_event`, e o app nunca sabia por que a trilha não
chegou. O SDK em JavaScript (o `livekit-client` 2.23) avisa: `RoomEvent.TrackSubscriptionFailed` com o
`SubscriptionError`, e o app de hoje manda um relatório com o nome dele.

**O que mudou** (no crate `livekit`, o mesmo caminho do `SubscribedQualityUpdate`):
- `rtc_session.rs`: o `SubscriptionResponse` vira o `SessionEvent::SubscriptionResponse`, que o `rtc_engine`
  passa como o `EngineEvent::SubscriptionResponse`;
- `room/mod.rs` (`handle_subscription_response`): acha o participante remoto que publicou a trilha e manda
  o `RoomEvent::TrackSubscriptionFailed` de sempre, pelo `RemoteParticipant::subscription_failed`. Como no
  SDK em JavaScript, uma trilha que nenhum participante publicou é ignorada (fica só no log, em `debug`);
- `track/mod.rs`: o `TrackError::SubscriptionFailed(SubscriptionError)`, com o texto
  `server could not subscribe to track: SE_TRACK_NOTFOUND` (o nome do protocolo). O enum do protocolo sai
  como `livekit::SubscriptionError`, como o `livekit::DisconnectReason`. O `TrackNotFound` de antes (a mídia
  que chega sem a publicação) continua igual.

**O teste** (`livekit/src/room/lifecycle_tests.rs`, `subscription_response_fails_published_track`, com o
`__lk-e2e-test` e um servidor, como os outros dali): um participante de mentira com uma trilha, um
`SubscriptionResponse` de uma trilha que ninguém publicou (nada acontece) e um da trilha dele (o
`TrackSubscriptionFailed` com o `SE_CODEC_UNSUPPORTED`, na ordem).

**O que a prova mostrou** (04/12/2026, `app-rust/crates/sala/examples/sala_real.rs`, cenário `trilha-falhou`,
no servidor próprio): o sinal passa por um repetidor local que conta ao cliente de um motor que o servidor não
tem; o cliente assina a trilha dele, o servidor de verdade desiste dela e manda o `SubscriptionResponse`
62,9 s depois (o `notFoundTimeout` de 1 min do livekit-server, mais o passo da reconciliação), e o evento
chega com o `SE_TRACK_NOTFOUND`. O app manda o mesmo relatório do Electron.

**Quando sai:** quando o SDK de cima ler o `SubscriptionResponse`. O PR é nosso (pede o OK do dono: é
público).
