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
| 6 | O áudio sintético só enquanto toca: a tarefa de 10 ms do `SyntheticAudioDevice` nasce no `StartPlayout` e para no `StopPlayout` (antes, rodava desde o `Init`, para sempre) | Nosso (a F3.13 do app, 14/12/2026); um PR para cima depois (o texto em inglês está na seção 6) | "Remendo 6: o áudio sintético só roda enquanto toca" |
| 7 | A estimativa por perda separa o ruído do Wi-Fi da internet cheia: o `WebRTC-Bwe-LossBasedBweV2` com os valores do Chrome e os tetos pela perda contando só o que passa de 8% | Nosso (18/12/2026, feito primeiro para o motor do Electron, no ramo `espelho-ffi-0.13.3`); o Chrome usa a mesma base desde o M137 | "Remendo 7: a perda do Wi-Fi não derruba a estimativa" |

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

## 6. O áudio sintético só enquanto toca

**O problema.** O `SyntheticAudioDevice` (o ADM que o `AdmProxy` usa quando ninguém pediu o áudio da
plataforma, o caso do app: o som que chega vai para o Rust pelo `NativeAudioStream`) criava no `Init` uma
tarefa de 10 ms (`RepeatingTaskHandle::Start`) que rodava para sempre e só fazia alguma coisa com o
`playing_` ligado (o `NeedMorePlayData`, que faz o WebRTC decodificar o som que chega). No Windows, cada
tarefa com atraso da fila de tarefas do libwebrtc (`rtc_base/task_queue_win.cc`) é também um relógio
multimídia de uma vez (`timeSetEvent`, que acorda a thread do `winmm.dll`) e um par `timeBeginPeriod(1)` /
`timeEndPeriod(1)` (o `CurrentTime()` dela). Com a sala conectada e nenhum som tocando, o processo acordava
~100 vezes por segundo à toa: a F3.10 do app mediu a thread `SyntheticAudioDevice` em 0,37% de um núcleo
(137 trocas de contexto por segundo) com a janela à vista e 0,58% (229/s) na bandeja, e a do `winmm.dll` em
0,22% (203/s) e 0,26% (255/s): mais da metade do que o app inteiro gastava parado.

**Quando o WebRTC chama o `StartPlayout` e o `StopPlayout`** (lido no libwebrtc fixado, o `m150_release` do
`webrtc-sdk/webrtc`, `audio/audio_state.cc`): o `AudioState::AddReceivingStream` (a primeira stream de som
que chega começa: o `AudioReceiveStreamImpl::Start`, quando o canal de voz passa a receber) chama o
`StartPlayout` se o ADM não está tocando (`Playing()`), e o `RemoveReceivingStream` chama o `StopPlayout`
quando a última sai (o canal para de receber, ou a stream é apagada). O `SetPlayout(false)` também para,
e aí quem puxa o som é o `NullAudioPoller` do próprio `AudioState`. O `AdmProxy` repassa os dois, chama o
`StartPlayout` de novo quando troca da plataforma para o sintético (o `SwitchPlayoutMode`) e chama o
`StopPlayout` dos dois ADMs em todo `StopPlayout`. O `timeBeginPeriod` não é de mais ninguém: só o
`CurrentTime()` da fila de tarefas do Windows chama, a cada tarefa com atraso, e devolve na hora (no
`webrtc.lib` pré-compilado da tag `webrtc-a545de4`, só o `task_queue_win.obj` importa o `timeBeginPeriod` e
o `timeSetEvent`).

**O que mudou** (`webrtc-sys/src/synthetic_audio_device.cpp` e o `.h`):
- o `Init` só cria a fila de tarefas; a tarefa de 10 ms nasce no `StartPlayout` e para no `StopPlayout`;
- o `StartPlayout` e o `StopPlayout` só agem quando o estado muda (o `playing_`), e então postam na fila de
  tarefas do próprio ADM o `UpdatePumpTask`, que confere o `playing_` e começa a tarefa (se não houver uma)
  ou para (`RepeatingTaskHandle::Stop`, que só pode rodar na fila da tarefa: por isso tudo do
  `audio_task_` acontece nela). Como o `UpdatePumpTask` só olha o estado de agora, qualquer sequência de
  chamadas deixa no máximo uma tarefa, no estado da última;
- a tarefa continua conferindo o `playing_` a cada volta: entre o `StopPlayout` e o `UpdatePumpTask` que a
  para, uma volta pode acontecer, e não faz nada;
- o `Terminate` apaga a fila (o `TaskQueueBase::Delete` garante que nenhuma tarefa está rodando nem vai
  começar), o que leva a tarefa junto, e solta o `audio_task_`: nada sobra depois do fim, e um `Init` de
  novo (com o `playing_` ainda ligado) começa outra;
- o `audio_transport_` começa `nullptr` (antes, sem valor) e a tarefa confere antes de chamar.

O tempo de cada volta não muda: o mesmo `RepeatingTaskHandle` de 10 ms, que se acerta pelo relógio. A
primeira volta acontece logo no `StartPlayout` (antes, numa fase qualquer da tarefa que já rodava).

**Os testes:** os de unidade do `webrtc-sys`, do `libwebrtc` e do `livekit` passam no Windows (189: 25, 65
e 99, com `cargo test -p webrtc-sys -p libwebrtc -p livekit --lib -- --test-threads=1`); os do `libwebrtc`
criam e destroem fábricas e conexões, o `Init` e o `Terminate` do ADM. Um teste próprio do remendo (que a
tarefa para) pediria olhar as threads de dentro do teste; a prova é a do app, abaixo, que conta as trocas de
contexto da thread do `SyntheticAudioDevice` em cada passo.

**O que a prova mostrou** (14/12/2026, a régua da F3.9 do app, `app-rust/provas/f39-medidas`, o app
parado 120 s com a sala conectada e ninguém assistido, o exe de antes e o de agora intercalados, duas vezes
cada; os números em `provas/f39-medidas/resultados/f313` e no `RESULTADOS-F313.md` do app):

| Parado | Antes | Agora |
|---|---|---|
| Na janela: o app (régua de fora, % de um núcleo) | 2,20 e 2,13 | 1,63 e 1,26 |
| Na janela: a thread `SyntheticAudioDevice` | 0,41 a 0,42%, 143 a 144/s | não acorda |
| Na janela: a thread do `winmm.dll` | 0,23 a 0,26%, 202 a 203/s | nem existe |
| Na janela: as trocas de contexto do processo | 859 a 864/s | 507 a 515/s |
| Na bandeja: o app | 2,29 e 1,65 | 0,99 e 0,97 |
| Na bandeja: `SyntheticAudioDevice` | 0,58 a 0,59%, 219 a 235/s | não acorda |
| Na bandeja: `winmm.dll` | 0,27 a 0,30%, 248 a 257/s | nem existe |
| Na bandeja: as trocas de contexto | 789 a 823/s | 322 a 325/s |

E a sequência que mais importa, no app de verdade (o cenário `som-de-novo` do harness da sala,
`app-rust/crates/app/testes/sala`, na sala `teste-f37a-som-de-novo`, as threads pelo comando `desenhos` do
modo de teste, 6 s cada): parado, a thread do SDK com 0 trocas por segundo; assistindo, 143/s, e o som
chega ao mixer do app (a fila com 18 a 22 ms, nenhuma falta); depois de parar de assistir, 0/s; assistindo
de novo, 143/s e o som de volta; com duas lives, uma tarefa só (145/s), que continua quando a que tocava
sai e para quando as duas saem. O mesmo cenário com o exe de antes falha nos 8 passos parados (de 142 a
159 trocas por segundo na thread do SDK e ~204 na do `winmm.dll`), e passa nos outros 16.

As provas do app que passam pelo SDK, de novo com o remendo: os cenários da sala que escutam (`assistir`,
`sons`, `duas`, `telas-som` e `telas-dupla`, todos passando), a P1 pelo SDK (`provas/p1-passagem`: 3.585
quadros em 60 s, 0 buracos, os pedidos de quadro-chave em 99 e 101 ms) e a P4 (`provas/p4-rede`: 0 portas TCP
escutando, o direto e o ICE-TCP com vídeo; o relay não rodou, sem a chave dele neste PC).

**Como refazer sobre uma base nova:** `git cherry-pick` deste commit. Ele só entra em conflito se o
`synthetic_audio_device.cpp` mudar em cima (o `AdmProxy` e o `SyntheticAudioDevice` são do SDK, não do
libwebrtc). Conferir no `audio/audio_state.cc` da versão nova que o `AddReceivingStream` e o
`RemoveReceivingStream` continuam chamando o `StartPlayout` e o `StopPlayout` do ADM.

**Para cima** (o texto do PR, em inglês):

> **webrtc-sys: run the SyntheticAudioDevice pump only while playing out**
>
> `SyntheticAudioDevice` started a 10 ms `RepeatingTask` in `Init()` that ran for the lifetime of the
> ADM, although it only does work while playout is on (`NeedMorePlayData`). On Windows every delayed task
> of the WebRTC task queue is also a one-shot multimedia timer (`timeSetEvent`, which wakes the `winmm`
> timer thread) plus a `timeBeginPeriod(1)`/`timeEndPeriod(1)` pair (`task_queue_win.cc`), so an idle
> process that has a `Room` connected but no remote audio wakes up ~200 times per second for nothing. We
> measured 0.6–0.85% of a core for these two threads in an otherwise idle desktop app.
>
> This change starts the pumping task in `StartPlayout()` and stops it in `StopPlayout()`. WebRTC calls
> them when the first remote audio stream starts and when the last one stops
> (`AudioState::AddReceivingStream`/`RemoveReceivingStream`), and `AdmProxy` forwards them (and calls
> `StartPlayout()` again when switching back from platform playout). Both only act on a state change and
> post an idempotent update to the ADM's own task queue, where the `RepeatingTaskHandle` is started and
> stopped (`Stop()` must run on the task's queue), so repeated calls never leave two tasks running.
> `Terminate()` deletes the queue, which guarantees no task is running or will run, and resets the handle
> so a later `Init()` can start a new task. `audio_transport_` is now initialized to `nullptr` and checked.
>
> Behavior while playing is unchanged: same 10 ms cadence, same `NeedMorePlayData` call. In an idle
> desktop app with a room connected, the `SyntheticAudioDevice` and `winmm` threads no longer wake at all (0.65–0.9% of a core and ~350–500 context switches per second less), and the whole
> process went from ~2.2% to ~1.0–1.5% of a core.

## 7. A perda do Wi-Fi não derruba a estimativa

**O problema.** Com o padrão deste libwebrtc (`webrtc-a545de4`), a estimativa por perda (`LossBasedBweV2`)
trata toda perda acima de 5% como internet cheia: o teto fica em 75 kbps / (perda − 5%). Com 10% de perda
aleatória, como num Wi-Fi ruim, a estimativa fica presa em ~1,4 Mbps, mesmo com a internet dando muito mais,
e a live em 1080p vira borrão. Aconteceu de verdade com o u4nted em 18/12/2026 (perda de 10% a 50% no envio).

**O que mudou** (`webrtc-sys/src/peer_connection_factory.cpp`): mais uma visão no `CompositeFieldTrials`,
com o `WebRTC-Bwe-LossBasedBweV2`:
- os valores que o Chrome força desde o M137 (e que viraram o padrão no M138): a estimativa nunca fica abaixo
  do que chega ao servidor (`LowerBoundByAckedRateFactor:1.0`);
- mais `InstantUpperBoundLossOffset:0.08,InherentLossUpperBoundOffset:0.08`: os tetos pela perda só contam
  a perda acima de 8%.

A variável `ESPELHO_BWE_PERDA` troca o valor nos testes; `padrao` desliga o remendo.

**A prova** (no motor do Electron, com este remendo no livekit-ffi 0.13.3 do SDK C++; 1080p30, servidor de
verdade, `tc` só no fluxo do motor; o `teste/perda.mjs` do motor refaz). O enviado em média:

| Rede | Padrão | Valores do Chrome | Com o remendo |
|---|---|---|---|
| 10% de perda aleatória | 1,16 Mbps | 1,18 | 2,29 |
| Limitador de 3 Mbps, sem fila | 2,42 | | 2,43 |
| Fila de 3 Mbps (60 pacotes) | 2,50 | | 2,48 |
| A mesma fila com 3% de perda | 2,33 | | 2,30 |

A internet cheia de verdade continua baixando a estimativa. Ao subir a base para um libwebrtc do M138 ou
mais novo, os valores do Chrome já são o padrão: fica só o par de offsets, e a tabela tem de ser medida de
novo.
