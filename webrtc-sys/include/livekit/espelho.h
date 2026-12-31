// Espelho Mágico: o que os remendos deste ramo dividem entre si (veja o PATCHES.md).
#pragma once

#include <atomic>
#include <chrono>
#include <condition_variable>
#include <cstdint>
#include <cstdlib>
#include <mutex>
#include <string>

namespace livekit_ffi::espelho {

// Uma variável de ambiente, ou vazio. Cada remendo tem a sua, para o A/B dos testes; "padrao" desliga.
inline std::string Variavel(const char* nome) {
  std::string valor;
#ifdef _WIN32
  char* env = nullptr;
  size_t len = 0;
  if (_dupenv_s(&env, &len, nome) == 0 && env) {
    valor = env;
    free(env);
  }
#else
  if (const char* env = std::getenv(nome)) valor = env;
#endif
  return valor;
}

inline bool Ligado(const char* nome) { return Variavel(nome) != "padrao"; }

// A entrega dos quadros já codificados ao WebRTC, um de cada vez. A fila do codificador do WebRTC joga fora
// um quadro se outro chega antes de ela pegar o primeiro ("there is a newer frame in flight"): certo para um
// quadro cru, mas num já codificado a cadeia quebra e a imagem para até o próximo quadro-chave. Acontece
// quando o codificador da placa engasga e devolve dois ou mais quadros de uma vez. Dividida entre a fonte (que
// entrega) e os quadros (que avisam quando saíram da fila, no Encode ou ao serem jogados fora).
class Entrega {
 public:
  // Antes de entregar um quadro: espera o anterior sair da fila, até `limite`. false: não saiu a tempo.
  bool Esperar(std::chrono::milliseconds limite) {
    std::unique_lock<std::mutex> l(mutex_);
    return saiu_.wait_for(l, limite, [&] { return pendentes_ == 0; });
  }
  void Entregou(uint64_t numero) {
    std::lock_guard<std::mutex> l(mutex_);
    pendentes_++;
    ultimo_ = numero;
  }
  // O quadro chegou ao codificador, ou foi jogado fora antes dele.
  void Saiu(uint64_t numero, bool jogado_fora) {
    {
      std::lock_guard<std::mutex> l(mutex_);
      pendentes_--;
      if (jogado_fora) (ultimo_ != numero ? jogados_na_fila_ : jogados_parado_)++;
    }
    saiu_.notify_all();
  }
  // Quantos foram jogados fora desde a última chamada: com um mais novo já na fila, e sem.
  void TirarJogados(int* na_fila, int* parado) {
    std::lock_guard<std::mutex> l(mutex_);
    *na_fila = jogados_na_fila_;
    *parado = jogados_parado_;
    jogados_na_fila_ = jogados_parado_ = 0;
  }

 private:
  std::mutex mutex_;
  std::condition_variable saiu_;
  int pendentes_ = 0;
  uint64_t ultimo_ = 0;
  int jogados_na_fila_ = 0, jogados_parado_ = 0;
};

}  // namespace livekit_ffi::espelho
