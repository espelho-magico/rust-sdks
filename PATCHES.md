# O livekit_ffi.dll do Espelho Mágico

Este ramo (`espelho-ffi-0.19.0` do fork `espelho-magico/rust-sdks`) é o livekit-ffi 0.19.0 que o SDK C++
do LiveKit 1.15.0 traz no zip (rust-sdks `7c1db582`, libwebrtc `webrtc-a6e4448`), com um remendo só. O
motor do Espelho Mágico (o app em Electron) usa o SDK C++ e troca o `livekit_ffi.dll` do zip por este; o
`cmake/baixar.cmake` do motor baixa o do release `livekit-ffi-0.19.0-espelho.N` e confere o SHA-256.

O ramo de antes, sobre o livekit-ffi 0.13.3 (SDK C++ 1.13.0), é o `espelho-ffi-0.13.3`.

## O remendo: a estimativa por perda

`webrtc-sys/src/peer_connection_factory.cpp` liga o `WebRTC-Bwe-LossBasedBweV2` com
`InstantUpperBoundLossOffset:0.08,InherentLossUpperBoundOffset:0.08`: os tetos pela perda só contam a perda
acima de 8% (o padrão é 5%). O resto fica no padrão deste libwebrtc, que já traz os valores que o Chrome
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

A variável de ambiente `ESPELHO_BWE_PERDA` troca o valor nos testes; `padrao` desliga o remendo.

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
