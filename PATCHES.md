# O livekit_ffi.dll do Espelho Mágico

Este ramo (`espelho-ffi-0.13.3` do fork `espelho-magico/rust-sdks`) é o livekit-ffi 0.13.3 que o SDK C++
do LiveKit 1.13.0 traz no zip (rust-sdks `ede8ac53`, libwebrtc `webrtc-a545de4`), com um remendo só. O
motor do Espelho Mágico (o app em Electron) usa o SDK C++ e troca o `livekit_ffi.dll` do zip por este; o
`cmake/baixar.cmake` do motor baixa o do release `livekit-ffi-0.13.3-espelho.N` e confere o SHA-256.

O app novo, em Rust, usa o ramo `espelho` (o mesmo remendo é o Remendo 7 do PATCHES.md de lá).

## O remendo: a estimativa por perda

`webrtc-sys/src/peer_connection_factory.cpp` liga o `WebRTC-Bwe-LossBasedBweV2`:
- com os valores que o Chrome força desde o M137 (e que viraram o padrão do libwebrtc no M138): a estimativa
  nunca fica abaixo do que chega ao servidor (`LowerBoundByAckedRateFactor:1.0`);
- e com `InstantUpperBoundLossOffset:0.08,InherentLossUpperBoundOffset:0.08`: os tetos pela perda só contam
  a perda acima de 8%.

Com o padrão deste libwebrtc, 10% de perda aleatória (um Wi-Fi ruim) prende a estimativa em ~1,4 Mbps, mesmo
com a internet dando muito mais. Medido no motor (1080p30, servidor de verdade, `tc` só no fluxo dele), o
enviado em média:

| Rede | Padrão | Valores do Chrome | Este |
|---|---|---|---|
| 10% de perda aleatória | 1,16 Mbps | 1,18 | 2,29 |
| Limitador de 3 Mbps, sem fila | 2,42 | | 2,43 |
| Fila de 3 Mbps (60 pacotes) | 2,50 | | 2,48 |
| A mesma fila com 3% de perda | 2,33 | | 2,30 |

A variável de ambiente `ESPELHO_BWE_PERDA` troca o valor nos testes; `padrao` desliga o remendo.

## Compilar

No Windows x64, com o Visual Studio 2022 (C++), o Rust estável, o `protoc` e o `libclang.dll` (do LLVM):

```
git submodule update --init --recursive
set PROTOC=C:\caminho\protoc.exe
set LIBCLANG_PATH=C:\caminho\llvm\bin
cargo build --package livekit-ffi --release
```

O libwebrtc vem já compilado (o `webrtc-sys-build` baixa o `webrtc-a545de4`). Sai em
`target/release/livekit_ffi.dll`, com as mesmas dependências do oficial (o CRT estático).
