//! Espelho Mágico: a banda de um vídeo que já chega codificado (`VideoEncoderBackend::PreEncoded`). O porquê de
//! cada número e as medidas estão no `PATCHES.md`; os ajustes do WebRTC ficam no `peer_connection_factory.cpp`.
//!
//! Cada um tem uma variável de ambiente para o A/B dos testes: `padrao` volta ao que o LiveKit faz.

use libwebrtc::rtp_sender::VideoEncoderBackend;

use crate::options::TrackPublishOptions;

/// O piso da estimativa, em kbps: o do motor, que nunca pede menos ao codificador (o `alvo_para`).
const PISO_KBPS: u64 = 300;

/// A maior taxa inicial, em kbps. O LiveKit começa em 90% do máximo da publicação, que no motor é um limite
/// largo (12 Mbps para todo mundo).
const INICIO_KBPS: u32 = 6000;

fn kbps(nome: &str, padrao: u64) -> Option<u64> {
    match std::env::var(nome) {
        Ok(v) if v == "padrao" => None,
        Ok(v) => Some(v.parse().unwrap_or(padrao)),
        Err(_) => Some(padrao),
    }
}

fn ja_codificado(options: &TrackPublishOptions) -> bool {
    options.video_encoder == VideoEncoderBackend::PreEncoded
}

/// O mínimo da camada, que vira o limite de baixo da estimativa (`ESPELHO_PISO`, em kbps). Só no vídeo já
/// codificado: no som, o mínimo reservaria banda à toa.
pub(crate) fn piso_bps(options: &TrackPublishOptions) -> Option<u64> {
    if !ja_codificado(options) {
        return None;
    }
    kbps("ESPELHO_PISO", PISO_KBPS).filter(|v| *v > 0).map(|v| v * 1000)
}

/// O teto da conexão de envio, com 10% de folga sobre o máximo da publicação (`ESPELHO_SONDA`, junto com os
/// ajustes de sondagem). Sem um teto, o WebRTC não sonda acima de 5 Mbps, e o resultado de uma sonda substitui a
/// estimativa. A folga deixa a sonda medir o máximo da publicação inteiro: o que ela mede sai um pouco abaixo do
/// que ela manda.
pub(crate) fn teto_da_conexao_bps(
    options: &TrackPublishOptions,
    maximo_bps: Option<u64>,
) -> Option<u64> {
    if !ja_codificado(options) || std::env::var("ESPELHO_SONDA").is_ok_and(|v| v == "padrao") {
        return None;
    }
    maximo_bps.map(|v| v + v / 10)
}

/// O limite da taxa inicial, em kbps (`ESPELHO_INICIO`).
pub(crate) fn inicio_kbps(options: &TrackPublishOptions) -> Option<u32> {
    if !ja_codificado(options) {
        return None;
    }
    kbps("ESPELHO_INICIO", INICIO_KBPS as u64).filter(|v| *v > 0).map(|v| v as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opcoes(video_encoder: VideoEncoderBackend) -> TrackPublishOptions {
        TrackPublishOptions { video_encoder, simulcast: false, ..Default::default() }
    }

    #[test]
    fn so_o_video_ja_codificado_muda() {
        let normal = opcoes(VideoEncoderBackend::Auto);
        assert_eq!(piso_bps(&normal), None);
        assert_eq!(teto_da_conexao_bps(&normal, Some(13_500_000)), None);
        assert_eq!(inicio_kbps(&normal), None);

        let nosso = opcoes(VideoEncoderBackend::PreEncoded);
        assert_eq!(piso_bps(&nosso), Some(300_000));
        assert_eq!(teto_da_conexao_bps(&nosso, Some(13_500_000)), Some(14_850_000));
        assert_eq!(teto_da_conexao_bps(&nosso, None), None);
        assert_eq!(inicio_kbps(&nosso), Some(6000));
    }
}
