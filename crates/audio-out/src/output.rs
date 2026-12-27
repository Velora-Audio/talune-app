//! Contratos de saída de áudio: tipos PCM e traits de push.
//!
//! O dono do fluxo (o motor) possuí um `Box<dyn Output>` e empurra blocos
//! prontos (`PcmBuffer`); nada aqui conhece TIDAL, rede ou decodificação —
//! este crate é só a porta de saída de áudio.

use std::fmt;

/// O id do dispositivo padrão do sistema no seletor das configurações:
/// no Linux é o `default` do ALSA, no Windows o padrão do WASAPI.
pub const DEFAULT_DEVICE_ID: &str = "default";

/// Um dispositivo de saída: o padrão do sistema ou um dispositivo dedicado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioDevice {
    /// O id para a configuração (`"default"`, `"hw:0,0"` ou um id WASAPI).
    pub id: String,
    /// O nome humano (`"Padrão do sistema"`, `"HDA Intel PCH, ALC1220 Analog"`).
    pub name: String,
    /// Se abre exclusivo (com reserva de dispositivo).
    pub exclusive: bool,
}

/// Ordena os dispositivos para o seletor das configurações: o padrão
/// primeiro, o resto por nome (a ordem do `list_devices` da referência).
pub fn ordenar_dispositivos(dispositivos: &mut [AudioDevice]) {
    dispositivos.sort_by(|a, b| {
        (a.id != DEFAULT_DEVICE_ID)
            .cmp(&(b.id != DEFAULT_DEVICE_ID))
            .then(a.name.cmp(&b.name))
    });
}

/// Resolve o id pedido na lista do seletor: o id ou o nome amigável resolve
/// sem fallback; sem pedido, `"default"` ou id desconhecido, vale o padrão
/// (o desconhecido marca fallback, para o log da chamada).
pub fn escolher_dispositivo(pedido: Option<&str>, dispositivos: &[AudioDevice]) -> (String, bool) {
    match pedido {
        Some(valor) if valor != DEFAULT_DEVICE_ID => {
            let achado = dispositivos
                .iter()
                .find(|d| d.id == valor)
                .or_else(|| dispositivos.iter().find(|d| d.name == valor));
            match achado {
                Some(dispositivo) => (dispositivo.id.clone(), false),
                None => (DEFAULT_DEVICE_ID.to_string(), true),
            }
        }
        _ => (DEFAULT_DEVICE_ID.to_string(), false),
    }
}

/// Amostragem que a saída aceita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PcmFormat {
    /// Sinal de 16 bits, little-endian.
    S16Le,
    /// Sinal de 32 bits, little-endian.
    S32Le,
}

impl PcmFormat {
    /// Bytes por amostra (de um canal).
    pub fn bytes_per_sample(self) -> usize {
        match self {
            PcmFormat::S16Le => 2,
            PcmFormat::S32Le => 4,
        }
    }
}

/// Formato negociado de um fluxo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamParams {
    /// Taxa de amostragem em Hz (ex.: 44_100).
    pub sample_rate: u32,
    /// Canais intercalados (ex.: 2 para estéreo).
    pub channels: u16,
    /// Codificação das amostras.
    pub format: PcmFormat,
    /// Largura do container das amostras (16 ou 32), coerente com `format`
    /// (`S16Le` → 16, `S32Le` → 32).
    pub bits: u8,
    /// Bits válidos por amostra: 16 para `S16Le`; 16..=32 para `S32Le`
    /// (24 para o hi-res do TIDAL, com os bits válidos no topo, como o
    /// decodificador entrega). A saída exclusiva lê daqui a profundidade
    /// da música.
    pub valid_bits: u8,
}

impl StreamParams {
    /// Parâmetros com a profundidade padrão do container (`S16Le` → 16/16,
    /// `S32Le` → 32/32). Quem conhece a profundidade real (o decodificador)
    /// preenche `bits`/`valid_bits` à mão.
    pub fn new(sample_rate: u32, channels: u16, format: PcmFormat) -> Self {
        let (bits, valid_bits) = match format {
            PcmFormat::S16Le => (16, 16),
            PcmFormat::S32Le => (32, 32),
        };
        Self {
            sample_rate,
            channels,
            format,
            bits,
            valid_bits,
        }
    }

    /// Bytes de um frame: todos os canais de uma amostra, intercalados.
    pub fn frame_size(&self) -> usize {
        self.channels as usize * self.format.bytes_per_sample()
    }
}

impl Default for StreamParams {
    /// S16 estéreo a 44,1 kHz — o chão comum da F2.
    fn default() -> Self {
        Self::new(44_100, 2, PcmFormat::S16Le)
    }
}

/// Bloco de PCM intercalado, little-endian, no formato declarado em `params`.
///
/// `Debug` nunca mostra os bytes — só o formato e o tamanho (PCM não é log).
#[derive(Clone)]
pub struct PcmBuffer {
    /// Formato das amostras deste bloco.
    pub params: StreamParams,
    /// Amostras intercaladas, little-endian.
    pub bytes: Vec<u8>,
}

impl fmt::Debug for PcmBuffer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PcmBuffer")
            .field("params", &self.params)
            .field("bytes", &format_args!("{} bytes", self.bytes.len()))
            .finish()
    }
}

/// Ajustes da saída, fixados quando a fábrica é montada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputOptions {
    /// Tamanho pedido para o buffer do dispositivo, em ms (o hardware pode
    /// arredondar). Quem monta as opções valida a faixa.
    pub buffer_ms: u32,
    /// Se o `pause` solta o dispositivo exclusivo (e a reserva dele). A saída
    /// compartilhada sempre fecha ao pausar: quem divide a placa é o servidor.
    pub release_on_pause: bool,
}

impl Default for OutputOptions {
    /// 100 ms, soltando a placa na pausa.
    fn default() -> Self {
        Self {
            buffer_ms: 100,
            release_on_pause: true,
        }
    }
}

/// Saída de áudio push: o dono do objeto empurra blocos inteiros.
///
/// Ciclo de vida:
/// - `start` abre o fluxo com o formato dado (um novo `start` troca o formato
///   em execução);
/// - `pause` **drena** e, salvo [`OutputOptions::release_on_pause`] desligado
///   na saída exclusiva, **libera** o dispositivo: o relógio para e
///   [`Output::played_frames`] não avança enquanto parado;
/// - `resume` retoma (reabrindo se preciso) **sem zerar** `played_frames`;
/// - `stop` encerra o fluxo.
pub trait Output: Send {
    /// Abre (ou reabre) o fluxo com esses parâmetros.
    fn start(&mut self, params: &StreamParams) -> Result<(), OutputError>;
    /// Entrega um bloco de PCM no formato do fluxo ativo.
    fn write(&mut self, buf: &PcmBuffer) -> Result<(), OutputError>;
    /// Drena (e libera, conforme as opções) o dispositivo; `played_frames`
    /// congela até o `resume`.
    fn pause(&mut self) -> Result<(), OutputError>;
    /// Retoma o dispositivo sem zerar `played_frames`.
    fn resume(&mut self) -> Result<(), OutputError>;
    /// Encerra o fluxo.
    fn stop(&mut self) -> Result<(), OutputError>;
    /// Frames de áudio já entregues a esta saída.
    fn played_frames(&self) -> u64;
    /// Entrega o ganho do jogador (0.0–1.0) ao controle de volume do próprio
    /// dispositivo. `true`: o dispositivo cuida do volume e quem chama deve
    /// mandar as amostras intactas. `false` (o padrão): não há controle, e o
    /// volume é por conta de quem chama. Vale perguntar de novo a cada
    /// `start` e `resume`.
    fn set_volume(&mut self, _gain: f64) -> bool {
        false
    }
}

/// Fábrica de saídas: abre o dispositivo padrão da plataforma.
pub trait OutputFactory: Send + Sync {
    /// Abre uma nova saída.
    fn open(&self) -> Result<Box<dyn Output>, OutputError>;
    /// Nome curto da implementação (ex.: `"alsa"`, `"fake"`).
    fn name(&self) -> &'static str;
}

/// Motivo tipado de um fallback para a saída compartilhada: o exclusivo
/// recusou, e a saída compartilhada assume com este motivo (o seletor de
/// dispositivo da Task 6 o mostra no status em vez de ficar mudo).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FallbackReason {
    /// Outro app ou o servidor de som segura o dispositivo.
    InUse,
    /// Sem permissão (grupo `audio`, sandbox).
    NotAllowed,
    /// O dispositivo sumiu.
    NoDevice,
    /// O dispositivo não toma o formato da faixa.
    Unsupported,
}

/// Erro da saída de áudio. Nunca carrega bytes de PCM — só uma mensagem curta
/// de diagnóstico (nem dados de áudio, nem segredos).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OutputError {
    /// Dispositivo indisponível (ocupado, ausente, sem permissão).
    #[error("dispositivo de áudio indisponível: {0}")]
    Unavailable(String),
    /// Falha de operação no dispositivo aberto.
    #[error("erro no dispositivo de áudio: {0}")]
    Failed(String),
    /// O dispositivo está em uso por outro programa ou pelo servidor de som.
    #[error("dispositivo de áudio em uso: {0}")]
    InUse(String),
    /// Sem permissão para abrir o dispositivo diretamente.
    #[error("sem permissão para o dispositivo de áudio: {0}")]
    NotAllowed(String),
    /// O dispositivo sumiu.
    #[error("dispositivo de áudio ausente: {0}")]
    NoDevice(String),
    /// O dispositivo não toma o formato da faixa.
    #[error("formato sem suporte no dispositivo de áudio: {0}")]
    Unsupported(String),
    /// A saída exclusiva recusou; a compartilhada assume com este motivo.
    #[error("saída exclusiva recusada ({reason:?}): {message}")]
    Fallback {
        reason: FallbackReason,
        message: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::{escolher_dispositivo, ordenar_dispositivos};

    fn dispositivo(id: &str, nome: &str) -> AudioDevice {
        AudioDevice {
            id: id.to_string(),
            name: nome.to_string(),
            exclusive: false,
        }
    }

    /// O seletor mostra o padrão primeiro e o resto por nome.
    #[test]
    fn ordenar_poe_padrao_primeiro_e_resto_por_nome() {
        let mut lista = vec![
            dispositivo("hw:1,0", "Placa Z"),
            dispositivo("hw:0,0", "Placa A"),
            dispositivo("default", "Padrão do sistema (compartilhado)"),
        ];
        ordenar_dispositivos(&mut lista);
        let ids: Vec<&str> = lista.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(ids, vec!["default", "hw:0,0", "hw:1,0"]);
    }

    /// Sem pedido, vale o padrão sem fallback.
    #[test]
    fn escolher_sem_pedido_cai_no_padrao() {
        let lista = vec![dispositivo("default", "Padrão"), dispositivo("x", "Caixa")];
        assert_eq!(
            escolher_dispositivo(None, &lista),
            ("default".to_string(), false)
        );
    }

    /// O `"default"` explícito também vale o padrão sem fallback.
    #[test]
    fn escolher_default_explicito_nao_e_fallback() {
        let lista = vec![dispositivo("default", "Padrão"), dispositivo("x", "Caixa")];
        assert_eq!(
            escolher_dispositivo(Some("default"), &lista),
            ("default".to_string(), false)
        );
    }

    /// O id conhecido resolve sem fallback.
    #[test]
    fn escolher_id_conhecido_resolve() {
        let lista = vec![dispositivo("default", "Padrão"), dispositivo("x", "Caixa")];
        assert_eq!(
            escolher_dispositivo(Some("x"), &lista),
            ("x".to_string(), false)
        );
    }

    /// O nome amigável também resolve (como o `get_device_with_name`).
    #[test]
    fn escolher_nome_amigavel_resolve() {
        let lista = vec![
            dispositivo("default", "Padrão"),
            dispositivo("x", "Caixa USB"),
        ];
        assert_eq!(
            escolher_dispositivo(Some("Caixa USB"), &lista),
            ("x".to_string(), false)
        );
    }

    /// O id desconhecido cai para o padrão COM fallback (para o log).
    #[test]
    fn escolher_desconhecido_cai_no_padrao_com_fallback() {
        let lista = vec![dispositivo("default", "Padrão"), dispositivo("x", "Caixa")];
        assert_eq!(
            escolher_dispositivo(Some("sumiu"), &lista),
            ("default".to_string(), true)
        );
    }

    #[test]
    fn pcm_buffer_debug_hides_bytes() {
        let params = StreamParams {
            sample_rate: 44_100,
            channels: 2,
            format: PcmFormat::S16Le,
            bits: 16,
            valid_bits: 16,
        };
        let buffer = PcmBuffer {
            params,
            bytes: [0xDE; 64].to_vec(),
        };
        let texto = format!("{buffer:?}");
        assert!(!texto.contains("222"), "byte 222 (0xDE) vazou em {texto:?}");
        assert!(!texto.contains("0xde"), "byte em hex vazou em {texto:?}");
        assert!(texto.contains("64"), "tamanho deveria aparecer: {texto:?}");
    }
}
