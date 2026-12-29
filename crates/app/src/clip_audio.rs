//! Política de áudio do clipe: ao entrar, o motor de música pausa e o clipe
//! toca o próprio áudio; ao sair (ou com erro nele), o motor volta ao estado
//! anterior. Clipe e música nunca tocam juntos.

/// Guarda o estado do motor ao entrar no clipe, para restaurá-lo na saída.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClipAudioPolicy {
    motor_tocava: bool,
}

impl ClipAudioPolicy {
    /// Ao entrar no clipe: guarda se o motor tocava e diz se ele deve pausar.
    pub fn entrar(motor_tocando: bool) -> (Self, bool) {
        (
            Self {
                motor_tocava: motor_tocando,
            },
            motor_tocando,
        )
    }

    /// Ao sair do clipe — ou com erro nele — diz se o motor deve retomar.
    pub fn retomar_na_saida(&self) -> bool {
        self.motor_tocava
    }
}

/// A saída de áudio do clipe: o dispositivo compartilhado da plataforma
/// (o do motor de música segue com ele, pausado). Se abrir falhar, quem
/// chama abre o clipe mudo (`Clip::open`) em vez de desistir do vídeo.
pub fn abrir_saida_do_clipe() -> Result<Box<dyn audio_out::Output>, audio_out::OutputError> {
    audio_out::OutputFactory::open(&fabrica_padrao())
}

/// A fábrica do dispositivo compartilhado, por plataforma (espelha a do
/// motor em `play.rs`, sempre no `default` do sistema).
#[cfg(target_os = "linux")]
fn fabrica_padrao() -> impl audio_out::OutputFactory {
    audio_out::AlsaFactory {
        device: audio_out::DeviceChoice::Default,
        options: audio_out::OutputOptions::default(),
    }
}

/// A fábrica do dispositivo compartilhado, por plataforma (espelha a do
/// motor em `play.rs`, sempre no `default` do sistema).
#[cfg(target_os = "windows")]
fn fabrica_padrao() -> impl audio_out::OutputFactory {
    audio_out::WasapiFactory { device_id: None }
}

/// A fábrica do dispositivo compartilhado, por plataforma (espelha a do
/// motor em `play.rs`, sempre no `default` do sistema).
#[cfg(target_os = "macos")]
fn fabrica_padrao() -> impl audio_out::OutputFactory {
    audio_out::CoreAudioFactory
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entrar_no_clipe_pausa_o_motor_e_sair_restaura() {
        // Motor tocando: entra pausando, sai retomando.
        let (politica, pausar) = ClipAudioPolicy::entrar(true);
        assert!(pausar);
        assert!(politica.retomar_na_saida());
        // Motor já pausado: entra sem pausar, sai sem retomar.
        let (politica, pausar) = ClipAudioPolicy::entrar(false);
        assert!(!pausar);
        assert!(!politica.retomar_na_saida());
    }
}
