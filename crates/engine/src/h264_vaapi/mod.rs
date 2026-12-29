//! Sonda VA-API (descodificação H.264 por hardware) com OpenH264 de reserva.
//!
//! Só por `dlopen` (`libva.so.2`/`libva-drm.so.2`), como o motor já faz
//! com a OpenH264: sem libva, a construção cai para o programa sem erro.
//! A conversão NV12→BGR é pura e testada; a submissão de fatias ao
//! hardware fica para quando houver GPU para verificar (ver o doc de
//! decisão em `docs/superpowers/specs/2026-12-28-vaapi-decision.md`).

use crate::h264::{DecodeError, Decoder, Frame, H264Error};

mod bitstream;
mod dpb;

/// Nomes tentados ao abrir a libva, do mais específico ao genérico.
pub const LIBVA_NAMES: &[&str] = &["libva.so.2", "libva.so"];
/// Nomes tentados ao abrir a libva-drm (o `vaGetDisplayDRM` mora nela).
pub const LIBVA_DRM_NAMES: &[&str] = &["libva-drm.so.2", "libva-drm.so"];

/// Converte um quadro NV12 (plano Y + plano UV intercalado) em BGR
/// entrelaçado (3 bytes por pixel, ordem B, G, R), na mesma matemática
/// BT.601 inteira do caminho de programa. O `stride` é o passo da linha
/// do Y em bytes (o UV usa o mesmo passo); o enchimento além da largura
/// é ignorado.
pub fn nv12_to_bgr(y: &[u8], uv: &[u8], width: usize, height: usize, stride: usize) -> Vec<u8> {
    fn prender(valor: i32) -> u8 {
        valor.clamp(0, 255) as u8
    }
    let mut bgr = Vec::with_capacity(width * height * 3);
    for linha in 0..height {
        for coluna in 0..width {
            let amostra_y = y.get(linha * stride + coluna).copied().unwrap_or(16) as i32;
            let base_uv = (linha / 2) * stride + (coluna / 2) * 2;
            let amostra_u = uv.get(base_uv).copied().unwrap_or(128) as i32;
            let amostra_v = uv.get(base_uv + 1).copied().unwrap_or(128) as i32;
            let diferenca_y = amostra_y - 16;
            let diferenca_u = amostra_u - 128;
            let diferenca_v = amostra_v - 128;
            bgr.push(prender((298 * diferenca_y + 516 * diferenca_u + 128) >> 8));
            bgr.push(prender(
                (298 * diferenca_y - 100 * diferenca_u - 208 * diferenca_v + 128) >> 8,
            ));
            bgr.push(prender((298 * diferenca_y + 409 * diferenca_v + 128) >> 8));
        }
    }
    bgr
}

/// O decodificador por hardware (VA-API): segura as bibliotecas abertas
/// e o ecrã VA. A sessão só existe quando a libva inicializou de verdade
/// contra um nó DRM; sem isso, `load` devolve `None` e quem chama segue
/// no programa.
pub struct VaapiDecoder {
    // Segura as aberturas: soltar fecha as bibliotecas.
    _va: libloading::Library,
    _va_drm: libloading::Library,
    // O `File` do nó DRM precisa viver enquanto o ecrã existir.
    _drm: std::fs::File,
    ecrã: *mut std::ffi::c_void,
    terminar: VaTerminarFn,
}

/// O descodificador da capa animada: hardware quando a VA-API prestou,
/// programa (OpenH264) nos outros casos.
pub enum AnyDecoder {
    Hardware(VaapiDecoder),
    Software(Decoder),
}

impl AnyDecoder {
    /// Tenta a VA-API primeiro e cai para a OpenH264; `None` sem nenhum
    /// dos dois — nunca pânico, quem chama pinta a capa estática.
    pub fn load_best() -> Option<Self> {
        if let Some(hardware) = VaapiDecoder::load() {
            return Some(Self::Hardware(hardware));
        }
        Decoder::load().map(Self::Software)
    }

    /// Se o quadro sai do hardware (a escada de qualidade começa no topo).
    pub fn is_hardware(&self) -> bool {
        matches!(self, Self::Hardware(_))
    }

    /// Alimenta a access unit e devolve o primeiro quadro pronto (`None`
    /// quando o decodificador consumiu e precisa de mais dados).
    pub fn decode(&mut self, au: &[u8]) -> Result<Option<Frame>, DecodeError> {
        match self {
            Self::Hardware(hardware) => hardware.decode(au),
            Self::Software(programa) => programa.decode(au),
        }
    }
}

impl VaapiDecoder {
    /// Abre a libva e inicializa contra o primeiro nó DRM que prestar;
    /// `None` em qualquer falha (sem libva, sem `/dev/dri`, sem GPU).
    /// A ativação exige `TALUNE_VAAPI=1`: a submissão de fatias ainda não
    /// foi verificada com GPU (ver o doc de decisão), então por omissão
    /// o caminho de programa — já medido — continua valendo.
    pub fn load() -> Option<Self> {
        if std::env::var("TALUNE_VAAPI").as_deref() != Ok("1") {
            return None;
        }
        Self::sondar(LIBVA_NAMES, LIBVA_DRM_NAMES)
    }

    /// Sonda com os nomes dados (os testes injetam nomes inexistentes).
    fn sondar(nomes_va: &[&str], nomes_drm: &[&str]) -> Option<Self> {
        for nome_va in nomes_va {
            // A abertura é insegura por natureza: o único efeito é mapear
            // a biblioteca, sem chamar nada dela.
            let Ok(va) = (unsafe { libloading::Library::new(nome_va) }) else {
                continue;
            };
            for nome_drm in nomes_drm {
                let Ok(va_drm) = (unsafe { libloading::Library::new(nome_drm) }) else {
                    continue;
                };
                // Só tenta os nós que existem: sem `/dev/dri`, nada abre.
                for placa in 128..136 {
                    let caminho = format!("/dev/dri/renderD{placa}");
                    if std::fs::metadata(&caminho).is_err() {
                        continue;
                    }
                    if let Some((ecrã, terminar, drm)) = Self::inicializar(&va, &va_drm, &caminho)
                    {
                        return Some(Self {
                            _va: va,
                            _va_drm: va_drm,
                            _drm: drm,
                            ecrã,
                            terminar,
                        });
                    }
                }
            }
        }
        None
    }

    /// Abre o nó DRM e inicializa a libva nele; o ecrã, o `vaTerminate` e
    /// o `File` (que precisa viver enquanto o ecrã existir). `None` se
    /// algo falhar.
    fn inicializar(
        va: &libloading::Library,
        va_drm: &libloading::Library,
        no_drm: &str,
    ) -> Option<(*mut std::ffi::c_void, VaTerminarFn, std::fs::File)> {
        let mostrar: VaMostrarDrmFn = unsafe { *va_drm.get(b"vaGetDisplayDRM").ok()? };
        let iniciar: VaIniciarFn = unsafe { *va.get(b"vaInitialize").ok()? };
        let terminar: VaTerminarFn = unsafe { *va.get(b"vaTerminate").ok()? };
        let drm = std::fs::File::open(no_drm).ok()?;
        let fd = std::os::unix::io::AsRawFd::as_raw_fd(&drm);
        // Só o efeito é mapear o ecrã; nada do fluxo é tocado aqui.
        let ecrã = unsafe { mostrar(fd) };
        if ecrã.is_null() {
            return None;
        }
        let mut maior = 0;
        let mut menor = 0;
        if unsafe { iniciar(ecrã, &mut maior, &mut menor) } != 0 {
            // Sem inicializar, o ecrã não serve: termina para não vazar.
            unsafe {
                terminar(ecrã);
            }
            return None;
        }
        Some((ecrã, terminar, drm))
    }

    /// Submissão de fatias ao hardware: ainda não verificada com GPU
    /// (ver o doc de decisão), então pede a capa estática em vez de
    /// fingir um quadro.
    fn decode(&mut self, _au: &[u8]) -> Result<Option<Frame>, DecodeError> {
        Err(H264Error::Unsupported)
    }
}

impl Drop for VaapiDecoder {
    fn drop(&mut self) {
        if !self.ecrã.is_null() {
            // O ecrã veio do `vaGetDisplayDRM`; o dono termina aqui.
            unsafe {
                (self.terminar)(self.ecrã);
            }
        }
    }
}

/// `VADisplay vaGetDisplayDRM(int fd)` (libva-drm).
type VaMostrarDrmFn = unsafe extern "C" fn(std::ffi::c_int) -> *mut std::ffi::c_void;
/// `VAStatus vaInitialize(VADisplay, int *major, int *minor)` (libva).
type VaIniciarFn = unsafe extern "C" fn(
    *mut std::ffi::c_void,
    *mut std::ffi::c_int,
    *mut std::ffi::c_int,
) -> std::ffi::c_int;
/// `VAStatus vaTerminate(VADisplay)` (libva).
type VaTerminarFn = unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int;

#[cfg(test)]
mod tests {
    use super::*;

    /// Cadeado dos testes que mexem em `TALUNE_VAAPI`: o ambiente é
    /// global ao processo, então esses testes rodam um de cada vez.
    static PORTA_VAAPI: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// Guarda que tira `TALUNE_VAAPI` do ambiente e devolve o valor
    /// antigo ao soltar, ainda com o cadeado preso (sem corrida).
    struct SemPortaVaapi {
        _cadeado: std::sync::MutexGuard<'static, ()>,
        antes: Option<String>,
    }

    impl SemPortaVaapi {
        fn nova() -> Self {
            let cadeado = PORTA_VAAPI.lock().unwrap_or_else(|erro| erro.into_inner());
            let antes = std::env::var("TALUNE_VAAPI").ok();
            unsafe { std::env::remove_var("TALUNE_VAAPI") };
            Self {
                _cadeado: cadeado,
                antes,
            }
        }
    }

    impl Drop for SemPortaVaapi {
        fn drop(&mut self) {
            if let Some(valor) = self.antes.take() {
                unsafe { std::env::set_var("TALUNE_VAAPI", valor) };
            }
        }
    }

    #[test]
    fn nv12_to_bgr_converte_cores_conhecidas() {
        // 2x2 por remendo: o par UV é partilhado pelo bloco inteiro.
        let casos: &[(&[u8], &[u8], &[u8])] = &[
            // Preto: Y=16, UV neutro → BGR zero.
            (&[16, 16, 16, 16], &[128, 128], &[0; 12]),
            // Branco: Y=235, UV neutro → BGR cheio.
            (&[235, 235, 235, 235], &[128, 128], &[255; 12]),
            // Vermelho puro: Y=76, U=85, V=255 → BGR (0, 0, 255).
            (
                &[76, 76, 76, 76],
                &[85, 255],
                &[0, 0, 255, 0, 0, 255, 0, 0, 255, 0, 0, 255],
            ),
        ];
        for (y, uv, esperado) in casos {
            assert_eq!(nv12_to_bgr(y, uv, 2, 2, 2), esperado.to_vec());
        }
    }

    #[test]
    fn nv12_to_bgr_respeita_stride() {
        // Largura 2 com passo 4: o enchimento após cada linha é ignorado.
        let y = [76u8, 76, 0xAA, 0xAA, 76, 76, 0xAA, 0xAA];
        let uv = [85u8, 255, 0xBB, 0xBB];
        let esperado = [0, 0, 255, 0, 0, 255, 0, 0, 255, 0, 0, 255];
        assert_eq!(nv12_to_bgr(&y, &uv, 2, 2, 4), esperado.to_vec());
    }

    #[test]
    fn vaapi_probe_falha_sem_biblioteca() {
        // Nomes inexistentes: a sonda nunca pânico nem trava.
        assert!(
            VaapiDecoder::sondar(
                &["libva-talune-inexistente.so"],
                &["libva-drm-talune-inexistente.so"]
            )
            .is_none()
        );
    }

    #[test]
    fn load_best_cai_para_software_sem_libva() {
        // Sem a porta explícita, o hardware nem é tentado: ou sai o
        // programa, ou nada — e nada quebra.
        let _sem_porta = SemPortaVaapi::nova();
        match AnyDecoder::load_best() {
            None => eprintln!("SKIP load_best: sem OpenH264 nem VA-API"),
            Some(decodificador) => assert!(
                !decodificador.is_hardware(),
                "sem TALUNE_VAAPI=1, só o programa vale"
            ),
        }
    }

    /// A mesma access unit IDR real do teste do programa (`h264_idr.264`,
    /// 64×64; ver `tests/fixtures/NOTICE.md`): pelo `AnyDecoder`, o
    /// programa decodifica igual — dimensões e RGB íntegro. Sem
    /// biblioteca, pula (não falha).
    #[test]
    fn any_decoder_software_decodifica_o_mesmo_fixture_de_antes() {
        let caminho = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/h264_idr.264");
        let bytes = std::fs::read(&caminho).expect("lê a fixture h264_idr.264");
        let _sem_porta = SemPortaVaapi::nova();
        let mut decodificador = match AnyDecoder::load_best() {
            Some(decodificador) => decodificador,
            None => {
                eprintln!("SKIP any_decoder_software: OpenH264 ausente");
                return;
            }
        };
        assert!(!decodificador.is_hardware());
        let quadro = decodificador
            .decode(&bytes)
            .expect("decodifica o IDR")
            .expect("o access unit IDR sai num quadro só");
        assert_eq!((quadro.width, quadro.height), (64, 64));
        assert_eq!(quadro.rgb.len(), 64 * 64 * 3);
        assert!(
            quadro.rgb.iter().any(|amostra| *amostra != 0),
            "quadro todo preto: nada foi decodificado"
        );
    }
}
