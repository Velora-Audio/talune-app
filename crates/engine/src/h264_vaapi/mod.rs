//! Descodificação H.264 por hardware (VA-API) com OpenH264 de reserva.
//!
//! Só por `dlopen` (`libva.so.2`/`libva-drm.so.2`), como o motor já faz
//! com a OpenH264: sem libva, sem `/dev/dri` ou sem perfil H.264 com
//! `VLD`, a construção cai para o programa sem erro. O `TALUNE_VAAPI=0`
//! força o programa (kill switch); o `TALUNE_VAAPI_DEVICE` escolhe o nó
//! DRM. O `LIBVA_DRIVER_NAME` do usuário é honrado (a libva lê sozinha;
//! nunca fixamos).
//!
//! - [`bitstream`]: sintaxe H.264 pura (SPS/PPS/fatia), sem GPU.
//! - [`dpb`]: ordem de imagem (POC) e buffer de decodificadas, sem GPU.
//! - [`VaapiDecoder::decode`]: envia a access unit à GPU e lê o NV12 de
//!   volta; qualquer falha (sintaxe fora do suportado, erro da VA,
//!   dispositivo perdido) vira [`H264Error::Unsupported`] e o
//!   [`AnyDecoder`] cai para o programa de vez naquele stream.

use std::collections::VecDeque;
use std::ffi::{c_int, c_void};

use crate::h264::{DecodeError, Decoder, Frame, H264Error, NAL_IDR, NAL_PPS, NAL_SPS};

mod bitstream;
mod dpb;

use bitstream::{
    Fatia, NalCru, PesoRef, Pps, Sps, divide_nals, parse_fatia, parse_pps, parse_sps,
    tira_emulation_prevention,
};
use dpb::{Dpb, FotoRef};

/// Nomes tentados ao abrir a libva, do mais específico ao genérico.
pub const LIBVA_NAMES: &[&str] = &["libva.so.2", "libva.so"];
/// Nomes tentados ao abrir a libva-drm (o `vaGetDisplayDRM` mora nela).
pub const LIBVA_DRM_NAMES: &[&str] = &["libva-drm.so.2", "libva-drm.so"];

// Perfis, entrypoint, formatos e flags copiados do `va.h` da libva 2.24
// (os layouts `repr(C)` abaixo espelham o header; os tamanhos são
// conferidos em tempo de compilação).
const VA_PROFILE_H264_MAIN: c_int = 6;
const VA_PROFILE_H264_HIGH: c_int = 7;
const VA_PROFILE_H264_CONSTRAINED_BASELINE: c_int = 13;
const VA_ENTRYPOINT_VLD: c_int = 1;
const VA_RT_FORMAT_YUV420: u32 = 0x0000_0001;
const VA_CONFIG_ATTRIB_RT_FORMAT: c_int = 0;
const VA_PICTURE_PARAM_BUFFER: c_int = 0;
const VA_IQ_MATRIX_BUFFER: c_int = 1;
const VA_SLICE_PARAM_BUFFER: c_int = 4;
const VA_SLICE_DATA_BUFFER: c_int = 5;
const VA_FOURCC_NV12: u32 = 0x3231_564e;
const VA_PROGRESSIVE: c_int = 0x1;
const VA_INVALID_ID: u32 = 0xffff_ffff;
const VA_PIC_INVALID: u32 = 0x0000_0001;
const VA_PIC_SHORT_TERM: u32 = 0x0000_0008;
const VA_SLICE_DATA_FLAG_ALL: u32 = 0x00;

/// `VAPictureH264` do `va.h` (libva 2.24): 5×`u32`/`i32` +
/// `va_reserved[VA_PADDING_LOW]` = 36 bytes, campo a campo.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct VaPictureH264 {
    picture_id: u32,
    frame_idx: u32,
    flags: u32,
    top_poc: i32,
    bottom_poc: i32,
    va_reserved: [u32; 4],
}

const _: () = assert!(size_of::<VaPictureH264>() == 36);

impl VaPictureH264 {
    /// Posição sem referência.
    fn invalida() -> Self {
        Self {
            picture_id: VA_INVALID_ID,
            flags: VA_PIC_INVALID,
            ..Self::default()
        }
    }

    /// Uma referência de curto prazo progressiva.
    fn curta(surface: u32, frame_num: u32, poc: i32) -> Self {
        Self {
            picture_id: surface,
            frame_idx: frame_num,
            flags: VA_PIC_SHORT_TERM,
            top_poc: poc,
            bottom_poc: poc,
            ..Self::default()
        }
    }
}

/// `VAPictureParameterBufferH264` do `va.h` (libva 2.24): a ordem dos
/// campos é a do header (`bit_depth_*` são `*_minus8`, os 3 de FMO seguem
/// presentes mas obsoletos, `va_reserved[VA_PADDING_MEDIUM]`) = 672 bytes.
/// `seq_fields`/`pic_fields` como `u32`; os bits seguem o header, ver
/// `seq_bits`/`pic_bits`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct VaPicParamH264 {
    curr_pic: VaPictureH264,
    refs: [VaPictureH264; 16],
    pic_w_mbs_minus1: u16,
    pic_h_mbs_minus1: u16,
    bit_depth_luma: u8,
    bit_depth_chroma: u8,
    num_ref_frames: u8,
    seq_fields: u32,
    num_slice_groups_minus1: u8,
    slice_group_map_type: u8,
    slice_group_change_rate_minus1: u16,
    pic_init_qp_minus26: i8,
    pic_init_qs_minus26: i8,
    chroma_qp_index_offset: i8,
    second_chroma_qp_index_offset: i8,
    pic_fields: u32,
    frame_num: u16,
    va_reserved: [u32; 8],
}

const _: () = assert!(size_of::<VaPicParamH264>() == 672);

/// `VAIQMatrixBufferH264` do `va.h` (libva 2.24): listas na ordem do
/// fluxo + `va_reserved[VA_PADDING_LOW]` = 240 bytes.
#[repr(C)]
#[derive(Clone, Copy)]
struct VaIqMatrixH264 {
    scaling_4x4: [[u8; 16]; 6],
    scaling_8x8: [[u8; 64]; 2],
    va_reserved: [u32; 4],
}

impl Default for VaIqMatrixH264 {
    // `[u8; 64]` não tem `Default` (só até 32): zera à mão.
    fn default() -> Self {
        Self {
            scaling_4x4: [[0; 16]; 6],
            scaling_8x8: [[0; 64]; 2],
            va_reserved: [0; 4],
        }
    }
}

const _: () = assert!(size_of::<VaIqMatrixH264>() == 240);

/// `VASliceParameterBufferH264` do `va.h` (libva 2.24): a ordem dos
/// campos é a do header (`slice_data_bit_offset`/`first_mb_in_slice`
/// `u16`, pesos `i16`, `va_reserved[VA_PADDING_LOW]`) = 3128 bytes.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct VaSliceParamH264 {
    slice_data_size: u32,
    slice_data_offset: u32,
    slice_data_flag: u32,
    slice_data_bit_offset: u16,
    first_mb_in_slice: u16,
    slice_type: u8,
    direct_spatial: u8,
    num_ref_l0: u8,
    num_ref_l1: u8,
    cabac_init_idc: u8,
    slice_qp_delta: i8,
    disable_deblock: u8,
    slice_alpha: i8,
    slice_beta: i8,
    ref_pic_list0: [VaPictureH264; 32],
    ref_pic_list1: [VaPictureH264; 32],
    luma_log2_denom: u8,
    chroma_log2_denom: u8,
    luma_weight_l0_flag: u8,
    luma_weight_l0: [i16; 32],
    luma_offset_l0: [i16; 32],
    chroma_weight_l0_flag: u8,
    chroma_weight_l0: [[i16; 2]; 32],
    chroma_offset_l0: [[i16; 2]; 32],
    luma_weight_l1_flag: u8,
    luma_weight_l1: [i16; 32],
    luma_offset_l1: [i16; 32],
    chroma_weight_l1_flag: u8,
    chroma_weight_l1: [[i16; 2]; 32],
    chroma_offset_l1: [[i16; 2]; 32],
    va_reserved: [u32; 4],
}

const _: () = assert!(size_of::<VaSliceParamH264>() == 3128);

/// `VAImageFormat` do `va.h` (libva 2.24): 8×`u32` +
/// `va_reserved[VA_PADDING_LOW]` = 48 bytes, campo a campo.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct VaImageFormat {
    fourcc: u32,
    byte_order: u32,
    bits_per_pixel: u32,
    depth: u32,
    red_mask: u32,
    green_mask: u32,
    blue_mask: u32,
    alpha_mask: u32,
    va_reserved: [u32; 4],
}

const _: () = assert!(size_of::<VaImageFormat>() == 48);

/// `VAImage` do `va.h` (libva 2.24): a ordem é a do header
/// (`width`/`height` `u16`, paleta `i32`, `component_order` `i8[4]`,
/// `va_reserved[VA_PADDING_LOW]`) = 120 bytes.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct VaImage {
    image_id: u32,
    format: VaImageFormat,
    buf: u32,
    width: u16,
    height: u16,
    data_size: u32,
    num_planes: u32,
    pitches: [u32; 3],
    offsets: [u32; 3],
    num_palette_entries: i32,
    entry_bytes: i32,
    component_order: [i8; 4],
    va_reserved: [u32; 4],
}

const _: () = assert!(size_of::<VaImage>() == 120);

/// `VAConfigAttrib` do `va.h` (`{ VAConfigAttribType; uint32_t }`:
/// 8 bytes, valor no offset 4 — onde o driver escreve os flags).
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct VaConfigAttrib {
    tipo: c_int,
    valor: u32,
}

const _: () = assert!(size_of::<VaConfigAttrib>() == 8);

/// `VADisplay vaGetDisplayDRM(int fd)` (libva-drm).
type VaMostrarDrmFn = unsafe extern "C" fn(c_int) -> *mut c_void;
/// `VAStatus vaInitialize(VADisplay, int *major, int *minor)` (libva).
type VaIniciarFn = unsafe extern "C" fn(*mut c_void, *mut c_int, *mut c_int) -> c_int;
/// `VAStatus vaTerminate(VADisplay)` (libva).
type VaTerminarFn = unsafe extern "C" fn(*mut c_void) -> c_int;
/// `int vaMaxNumEntrypoints(VADisplay)` (libva).
type VaMaxEntrypointsFn = unsafe extern "C" fn(*mut c_void) -> c_int;
/// `VAStatus vaQueryConfigEntrypoints(...)` (libva).
type VaEntrypointsFn = unsafe extern "C" fn(*mut c_void, c_int, *mut c_int, *mut c_int) -> c_int;
/// `VAStatus vaGetConfigAttributes(...)` (libva).
type VaAtribsFn =
    unsafe extern "C" fn(*mut c_void, c_int, c_int, *mut VaConfigAttrib, c_int) -> c_int;
/// `VAStatus vaCreateConfig(...)` (libva).
type VaCriaConfigFn =
    unsafe extern "C" fn(*mut c_void, c_int, c_int, *mut VaConfigAttrib, c_int, *mut u32) -> c_int;
/// `VAStatus vaDestroyConfig(VADisplay, VAConfigID)` (libva).
type VaDestroiConfigFn = unsafe extern "C" fn(*mut c_void, u32) -> c_int;
/// `VAStatus vaCreateSurfaces(...)` (libva; sem atributos aqui).
type VaCriaSurfacesFn =
    unsafe extern "C" fn(*mut c_void, u32, u32, u32, *mut u32, u32, *mut c_void, u32) -> c_int;
/// `VAStatus vaDestroySurfaces(VADisplay, VASurfaceID*, int)` (libva).
type VaDestroiSurfacesFn = unsafe extern "C" fn(*mut c_void, *mut u32, c_int) -> c_int;
/// `VAStatus vaCreateContext(...)` (libva).
type VaCriaContextoFn =
    unsafe extern "C" fn(*mut c_void, u32, c_int, c_int, c_int, *mut u32, c_int, *mut u32) -> c_int;
/// `VAStatus vaDestroyContext(VADisplay, VAContextID)` (libva).
type VaDestroiContextoFn = unsafe extern "C" fn(*mut c_void, u32) -> c_int;
/// `VAStatus vaCreateBuffer(...)` (libva).
type VaCriaBufferFn =
    unsafe extern "C" fn(*mut c_void, u32, c_int, u32, u32, *mut c_void, *mut u32) -> c_int;
/// `VAStatus vaDestroyBuffer(VADisplay, VABufferID)` (libva).
type VaDestroiBufferFn = unsafe extern "C" fn(*mut c_void, u32) -> c_int;
/// `VAStatus vaBeginPicture(VADisplay, VAContextID, VASurfaceID)` (libva).
type VaComecaQuadroFn = unsafe extern "C" fn(*mut c_void, u32, u32) -> c_int;
/// `VAStatus vaRenderPicture(VADisplay, VAContextID, VABufferID*, int)` (libva).
type VaEnviaQuadroFn = unsafe extern "C" fn(*mut c_void, u32, *mut u32, c_int) -> c_int;
/// `VAStatus vaEndPicture(VADisplay, VAContextID)` (libva).
type VaTerminaQuadroFn = unsafe extern "C" fn(*mut c_void, u32) -> c_int;
/// `VAStatus vaSyncSurface(VADisplay, VASurfaceID)` (libva).
type VaSincronizaFn = unsafe extern "C" fn(*mut c_void, u32) -> c_int;
/// `VAStatus vaSyncSurface2(VADisplay, VASurfaceID, uint64_t ns)` (libva).
type VaSincroniza2Fn = unsafe extern "C" fn(*mut c_void, u32, u64) -> c_int;
/// `VAStatus vaDeriveImage(VADisplay, VASurfaceID, VAImage*)` (libva).
type VaDerivaImagemFn = unsafe extern "C" fn(*mut c_void, u32, *mut VaImage) -> c_int;
/// `VAStatus vaGetImage(...)` (libva).
type VaPegaImagemFn = unsafe extern "C" fn(*mut c_void, u32, c_int, c_int, u32, u32, u32) -> c_int;
/// `VAStatus vaCreateImage(...)` (libva).
type VaCriaImagemFn =
    unsafe extern "C" fn(*mut c_void, *mut VaImageFormat, c_int, c_int, *mut VaImage) -> c_int;
/// `VAStatus vaDestroyImage(VADisplay, VAImageID)` (libva).
type VaDestroiImagemFn = unsafe extern "C" fn(*mut c_void, u32) -> c_int;
/// `int vaMaxNumImageFormats(VADisplay)` (libva).
type VaMaxFormatosFn = unsafe extern "C" fn(*mut c_void) -> c_int;
/// `VAStatus vaQueryImageFormats(...)` (libva).
type VaFormatosFn = unsafe extern "C" fn(*mut c_void, *mut VaImageFormat, *mut c_int) -> c_int;
/// `VAStatus vaMapBuffer(VADisplay, VABufferID, void**)` (libva).
type VaMapeiaFn = unsafe extern "C" fn(*mut c_void, u32, *mut *mut c_void) -> c_int;
/// `VAStatus vaUnmapBuffer(VADisplay, VABufferID)` (libva).
type VaDesmapeiaFn = unsafe extern "C" fn(*mut c_void, u32) -> c_int;

/// Os símbolos da libva usados (só endereços; a chamada valida tudo).
#[derive(Clone, Copy)]
struct FuncoesVa {
    terminar: VaTerminarFn,
    max_entrypoints: VaMaxEntrypointsFn,
    entrypoints: VaEntrypointsFn,
    atribs: VaAtribsFn,
    cria_config: VaCriaConfigFn,
    destroi_config: VaDestroiConfigFn,
    cria_surfaces: VaCriaSurfacesFn,
    destroi_surfaces: VaDestroiSurfacesFn,
    cria_contexto: VaCriaContextoFn,
    destroi_contexto: VaDestroiContextoFn,
    cria_buffer: VaCriaBufferFn,
    destroi_buffer: VaDestroiBufferFn,
    comeca_quadro: VaComecaQuadroFn,
    envia_quadro: VaEnviaQuadroFn,
    termina_quadro: VaTerminaQuadroFn,
    sincroniza: VaSincronizaFn,
    sincroniza2: Option<VaSincroniza2Fn>,
    deriva_imagem: VaDerivaImagemFn,
    pega_imagem: VaPegaImagemFn,
    cria_imagem: VaCriaImagemFn,
    destroi_imagem: VaDestroiImagemFn,
    max_formatos: VaMaxFormatosFn,
    formatos: VaFormatosFn,
    mapeia: VaMapeiaFn,
    desmapeia: VaDesmapeiaFn,
}

impl FuncoesVa {
    /// Carrega todos os símbolos (`None` se algum faltar, menos o
    /// `vaSyncSurface2`, que é opcional — sem ele vale o sem timeout).
    fn carrega(va: &libloading::Library) -> Option<Self> {
        Some(Self {
            terminar: carrega(va, b"vaTerminate")?,
            max_entrypoints: carrega(va, b"vaMaxNumEntrypoints")?,
            entrypoints: carrega(va, b"vaQueryConfigEntrypoints")?,
            atribs: carrega(va, b"vaGetConfigAttributes")?,
            cria_config: carrega(va, b"vaCreateConfig")?,
            destroi_config: carrega(va, b"vaDestroyConfig")?,
            cria_surfaces: carrega(va, b"vaCreateSurfaces")?,
            destroi_surfaces: carrega(va, b"vaDestroySurfaces")?,
            cria_contexto: carrega(va, b"vaCreateContext")?,
            destroi_contexto: carrega(va, b"vaDestroyContext")?,
            cria_buffer: carrega(va, b"vaCreateBuffer")?,
            destroi_buffer: carrega(va, b"vaDestroyBuffer")?,
            comeca_quadro: carrega(va, b"vaBeginPicture")?,
            envia_quadro: carrega(va, b"vaRenderPicture")?,
            termina_quadro: carrega(va, b"vaEndPicture")?,
            sincroniza: carrega(va, b"vaSyncSurface")?,
            sincroniza2: carrega(va, b"vaSyncSurface2"),
            deriva_imagem: carrega(va, b"vaDeriveImage")?,
            pega_imagem: carrega(va, b"vaGetImage")?,
            cria_imagem: carrega(va, b"vaCreateImage")?,
            destroi_imagem: carrega(va, b"vaDestroyImage")?,
            max_formatos: carrega(va, b"vaMaxNumImageFormats")?,
            formatos: carrega(va, b"vaQueryImageFormats")?,
            mapeia: carrega(va, b"vaMapBuffer")?,
            desmapeia: carrega(va, b"vaUnmapBuffer")?,
        })
    }
}

/// Copia o endereço do símbolo (nada é chamado aqui).
fn carrega<T: Copy>(lib: &libloading::Library, nome: &[u8]) -> Option<T> {
    // SAFETY: só lê o endereço do símbolo para chamar depois com checks.
    unsafe { lib.get(nome).ok().map(|s: libloading::Symbol<T>| *s) }
}

/// Destrutor RAII dos objetos VA de um quadro (buffers e imagem mapeada):
/// tudo criado no envio morre no fim do escopo, com erro ou sem.
struct GuardaVa {
    funcoes: FuncoesVa,
    ecra: *mut c_void,
    buffers: Vec<u32>,
    imagem: Option<u32>,
    mapeado: Option<u32>,
}

impl GuardaVa {
    fn novo(funcoes: FuncoesVa, ecra: *mut c_void) -> Self {
        Self {
            funcoes,
            ecra,
            buffers: Vec::new(),
            imagem: None,
            mapeado: None,
        }
    }

    fn guarda_buffer(&mut self, id: u32) {
        self.buffers.push(id);
    }
}

impl Drop for GuardaVa {
    fn drop(&mut self) {
        let funcoes = self.funcoes;
        for buffer in self.buffers.drain(..) {
            // SAFETY: id criado nesta sessão e ainda válido; erro ignorado.
            unsafe {
                (funcoes.destroi_buffer)(self.ecra, buffer);
            }
        }
        if let Some(buffer) = self.mapeado.take() {
            // SAFETY: buffer mapeado acima e ainda válido; erro ignorado.
            unsafe {
                (funcoes.desmapeia)(self.ecra, buffer);
            }
        }
        if let Some(imagem) = self.imagem.take() {
            // SAFETY: imagem criada acima e já desmapeada; erro ignorado.
            unsafe {
                (funcoes.destroi_imagem)(self.ecra, imagem);
            }
        }
    }
}

/// Motivo interno da falha no hardware: a etapa que falhou (chamada
/// da libva ou passo do parse/sintaxe) e o status devolvido pela VA
/// (0 quando não houve chamada — erro de sintaxe ou decisão de cair).
/// O erro público segue [`H264Error::Unsupported`]; o motivo existe só
/// para diagnóstico (log, `TALUNE_VAAPI_TRACE=1` e o pânico do teste).
#[derive(Clone, Debug, PartialEq, Eq)]
struct MotivoVaapi {
    etapa: &'static str,
    status: c_int,
    /// Os argumentos da chamada que falhou (só a sessão preenche, via
    /// [`FalhaVa::com_argumentos`): perfil, tamanhos, ids — para o diff
    /// contra a sonda C de referência (`.sdd-out/va-probe-ref.c`).
    detalhe: String,
}

impl std::fmt::Display for MotivoVaapi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (status VA {})", self.etapa, self.status)?;
        if !self.detalhe.is_empty() {
            write!(f, " [{}]", self.detalhe)?;
        }
        Ok(())
    }
}

/// Erro interno do caminho de hardware: o [`H264Error`] público mais o
/// motivo observável (ver [`MotivoVaapi`]).
#[derive(Clone, Debug, PartialEq, Eq)]
struct FalhaVa {
    erro: H264Error,
    motivo: MotivoVaapi,
}

impl FalhaVa {
    /// Falha de chamada da libva (o status do driver vai junto).
    fn va(etapa: &'static str, status: c_int) -> Self {
        Self {
            erro: H264Error::Unsupported,
            motivo: MotivoVaapi {
                etapa,
                status,
                detalhe: String::new(),
            },
        }
    }

    /// Falha de sintaxe ou decisão de cair (sem chamada; status 0).
    fn passo(etapa: &'static str, erro: H264Error) -> Self {
        Self {
            erro,
            motivo: MotivoVaapi {
                etapa,
                status: 0,
                detalhe: String::new(),
            },
        }
    }

    /// Anexa os argumentos da chamada ao motivo (diagnóstico da sessão:
    /// o texto sai no log, no trace e no pânico do teste de GPU).
    fn com_argumentos(mut self, argumentos: impl Into<String>) -> Self {
        self.motivo.detalhe = argumentos.into();
        self
    }
}

/// Anexa a etapa ao erro de sintaxe (vira motivo interno).
trait ComEtapa<T> {
    fn etapa(self, etapa: &'static str) -> Result<T, FalhaVa>;
}

impl<T> ComEtapa<T> for Result<T, H264Error> {
    fn etapa(self, etapa: &'static str) -> Result<T, FalhaVa> {
        self.map_err(|erro| FalhaVa::passo(etapa, erro))
    }
}

/// Converte um quadro NV12 (plano Y + plano UV intercalado) em BGR
/// entrelaçado (3 bytes por pixel, ordem B, G, R), na mesma matemática
/// BT.601 inteira do caminho de programa. Cada plano tem seu passo em
/// bytes (`pitches[0]` e `pitches[1]` da imagem VA); o enchimento além
/// da largura é ignorado.
pub fn nv12_to_bgr(
    y: &[u8],
    uv: &[u8],
    width: usize,
    height: usize,
    stride: usize,
    stride_uv: usize,
) -> Vec<u8> {
    fn prender(valor: i32) -> u8 {
        valor.clamp(0, 255) as u8
    }
    let mut bgr = Vec::with_capacity(width * height * 3);
    for linha in 0..height {
        for coluna in 0..width {
            let amostra_y = y.get(linha * stride + coluna).copied().unwrap_or(16) as i32;
            let base_uv = (linha / 2) * stride_uv + (coluna / 2) * 2;
            let amostra_u = uv.get(base_uv).copied().unwrap_or(128) as i32;
            let amostra_v = uv.get(base_uv + 1).copied().unwrap_or(128) as i32;
            let diferenca_y = amostra_y - 16;
            let diferenca_u = amostra_u - 128;
            let diferenca_v = amostra_v - 128;
            // Ordem R, G, B: o mesmo contrato de `Frame.rgb` do programa.
            bgr.push(prender((298 * diferenca_y + 409 * diferenca_v + 128) >> 8));
            bgr.push(prender(
                (298 * diferenca_y - 100 * diferenca_u - 208 * diferenca_v + 128) >> 8,
            ));
            bgr.push(prender((298 * diferenca_y + 516 * diferenca_u + 128) >> 8));
        }
    }
    bgr
}

/// O descodificador da capa animada: hardware quando a VA-API prestou,
/// programa (OpenH264) nos outros casos — e para onde o hardware cai de
/// vez na primeira falha (a AU da queda se perde; o programa virgem só
/// ressincroniza no próximo IDR).
pub enum AnyDecoder {
    Hardware(Box<VaapiDecoder>),
    Software(Decoder),
}

impl AnyDecoder {
    /// Tenta a VA-API primeiro e cai para a OpenH264; `None` sem nenhum
    /// dos dois — nunca pânico, quem chama pinta a capa estática. O
    /// `TALUNE_VAAPI=0` pula o hardware (kill switch).
    pub fn load_best() -> Option<Self> {
        if let Some(hardware) = VaapiDecoder::load() {
            return Some(Self::Hardware(Box::new(hardware)));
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
            Self::Hardware(hardware) => match hardware.decode(au) {
                Err(H264Error::Unsupported) => {
                    let mut programa = Decoder::load().ok_or(H264Error::MissingLibrary)?;
                    let saida = programa.decode(au);
                    *self = Self::Software(programa);
                    // A AU da queda raramente sai no programa virgem (sem
                    // o SPS/IDR, nada ressincroniza): engole o erro uma vez
                    // e deixa o stream realimentar do próximo IDR.
                    match saida {
                        Err(_) => Ok(None),
                        ok => ok,
                    }
                }
                outro => outro,
            },
            Self::Software(programa) => programa.decode(au),
        }
    }

    /// Drena o que ficou no buffer de reordenação no fim do fluxo.
    pub fn flush(&mut self) -> Result<Option<Frame>, DecodeError> {
        match self {
            Self::Hardware(hardware) => hardware.flush(),
            Self::Software(programa) => programa.flush(),
        }
    }
}

/// Quantas surfaces a sessão segura (16 refs + atual + folga).
const N_SURFACES: u32 = 20;

/// A sessão VA de uma geometria/perfil: config, contexto e o pool de
/// surfaces (só ids; o dono destrói na troca e no `Drop`).
struct Sessao {
    perfil: c_int,
    largura: u32,
    altura: u32,
    config: u32,
    contexto: u32,
    surfaces: Vec<u32>,
    livres: Vec<u32>,
}

/// O decodificador por hardware (VA-API): segura as bibliotecas abertas,
/// o ecrã VA e a sessão da geometria atual (criada no primeiro SPS).
/// Soltar destrói sessão e ecrã, nessa ordem, e fecha as bibliotecas.
pub struct VaapiDecoder {
    // Segura as aberturas: soltar fecha as bibliotecas.
    _va: libloading::Library,
    _va_drm: libloading::Library,
    // O `File` do nó DRM precisa viver enquanto o ecrã existir.
    _drm: std::fs::File,
    funcoes: FuncoesVa,
    ecra: *mut c_void,
    perfis: Vec<c_int>,
    sessao: Option<Sessao>,
    sps: Option<Sps>,
    pps: Option<Pps>,
    dpb: Option<Dpb<Frame>>,
    fila: VecDeque<Frame>,
    /// Motivo da última falha do `decode` (lido no teste de
    /// equivalência; limpo a cada `decode` que presta).
    #[allow(dead_code)]
    ultimo_motivo: Option<MotivoVaapi>,
}

impl VaapiDecoder {
    /// Abre a libva e inicializa contra o primeiro nó DRM que prestar
    /// (com perfil H.264 + `VLD`); `None` em qualquer falha (sem libva,
    /// sem `/dev/dri`, sem GPU, kill switch) — quem chama segue no
    /// programa.
    pub fn load() -> Option<Self> {
        if std::env::var("TALUNE_VAAPI").as_deref() == Ok("0") {
            return None;
        }
        Self::sondar(LIBVA_NAMES, LIBVA_DRM_NAMES)
    }

    /// Sonda com os nomes dados (os testes injetam nomes inexistentes).
    fn sondar(nomes_va: &[&str], nomes_drm: &[&str]) -> Option<Self> {
        let nos = Self::nos_candidatos();
        for nome_va in nomes_va {
            // SAFETY: a abertura só mapeia a biblioteca, sem chamar nada.
            let Ok(va) = (unsafe { libloading::Library::new(nome_va) }) else {
                continue;
            };
            for nome_drm in nomes_drm {
                // SAFETY: idem, só mapeia.
                let Ok(va_drm) = (unsafe { libloading::Library::new(nome_drm) }) else {
                    continue;
                };
                // Só tenta os nós que existem: sem `/dev/dri`, nada abre.
                for no in &nos {
                    if std::fs::metadata(no).is_err() {
                        continue;
                    }
                    if let Some((ecra, funcoes, perfis, drm)) = Self::inicializar(&va, &va_drm, no)
                    {
                        return Some(Self {
                            _va: va,
                            _va_drm: va_drm,
                            _drm: drm,
                            funcoes,
                            ecra,
                            perfis,
                            sessao: None,
                            sps: None,
                            pps: None,
                            dpb: None,
                            fila: VecDeque::new(),
                            ultimo_motivo: None,
                        });
                    }
                }
            }
        }
        None
    }

    /// Os nós DRM candidatos: o do `TALUNE_VAAPI_DEVICE` ou os `renderD*`,
    /// com o da GPU que desenha primeiro (ver [`ordena_nos`]).
    fn nos_candidatos() -> Vec<String> {
        if let Ok(no) = std::env::var("TALUNE_VAAPI_DEVICE")
            && !no.trim().is_empty()
        {
            return vec![no];
        }
        let nos: Vec<NoDrm> = (128..136)
            .map(|placa| {
                let nome = format!("renderD{placa}");
                let dispositivo = id_pci_do_no(&nome);
                NoDrm {
                    caminho: format!("/dev/dri/{nome}"),
                    dispositivo,
                }
            })
            .collect();
        ordena_nos(&nos, gpu_que_desenha())
    }
}

/// Um nó DRM candidato com o id PCI lido do sysfs (`device`, ex.
/// `0x2820`); `None` quando o sysfs não tem o id (o nó segue na lista,
/// sem preferência).
#[derive(Clone, Debug, PartialEq, Eq)]
struct NoDrm {
    caminho: String,
    dispositivo: Option<u32>,
}

/// Ordena os nós tentando primeiro o da GPU que desenha (o id vem da
/// `ZED_DEVICE_ID`, ex. `0x2820`): estável, e sem a variável (ou sem o
/// id bater em nenhum nó) a ordem não muda — a sonda então cai no
/// primeiro que presta.
fn ordena_nos(nos: &[NoDrm], gpu_que_desenha: Option<u32>) -> Vec<String> {
    let mut preferidos = Vec::with_capacity(nos.len());
    let mut resto = Vec::with_capacity(nos.len());
    for no in nos {
        if gpu_que_desenha.is_some_and(|id| no.dispositivo == Some(id)) {
            preferidos.push(no.caminho.clone());
        } else {
            resto.push(no.caminho.clone());
        }
    }
    preferidos.extend(resto);
    preferidos
}

/// O id PCI da GPU que desenha, da `ZED_DEVICE_ID` (`"0x2820"`); `None`
/// sem a variável ou ilegível (aí vale a ordem original).
fn gpu_que_desenha() -> Option<u32> {
    std::env::var("ZED_DEVICE_ID")
        .ok()
        .as_deref()
        .and_then(interpreta_id_pci)
}

/// Lê um id PCI em hex (`"0x2820\n"` do sysfs, com ou sem o prefixo);
/// ausente ou ilegível vira `None` (sem erro).
fn interpreta_id_pci(texto: &str) -> Option<u32> {
    let texto = texto.trim();
    let digitos = texto
        .strip_prefix("0x")
        .or_else(|| texto.strip_prefix("0X"))
        .unwrap_or(texto);
    u32::from_str_radix(digitos, 16).ok()
}

/// O id PCI (`device`, ex. `0x2820`) do nó render no sysfs
/// (`/sys/class/drm/<render>/device/device`); `None` quando ausente ou
/// ilegível (o nó segue na lista, sem preferência).
fn id_pci_do_no(nome_render: &str) -> Option<u32> {
    let caminho = std::path::Path::new("/sys/class/drm")
        .join(nome_render)
        .join("device")
        .join("device");
    std::fs::read_to_string(&caminho)
        .ok()
        .as_deref()
        .and_then(interpreta_id_pci)
}

impl VaapiDecoder {
    /// Abre o nó DRM em leitura+escrita (O_RDWR, como a sonda C de
    /// referência e o `vainfo`): o driver aloca os buffers do contexto
    /// pelo fd, e com O_RDONLY (`File::open`) o `vaCreateContext` falha
    /// com ALLOCATION_FAILED (status VA 2) no iHD real — o resto
    /// (`vaCreateConfig`, `vaCreateSurfaces`) passa porque não aloca.
    fn abre_no_drm(no_drm: &str) -> Option<std::fs::File> {
        std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(no_drm)
            .ok()
    }

    /// Abre o nó DRM, inicializa a libva e sonda os perfis H.264 com
    /// `VLD`; `None` se algo falhar (com tudo já destruído).
    fn inicializar(
        va: &libloading::Library,
        va_drm: &libloading::Library,
        no_drm: &str,
    ) -> Option<(*mut c_void, FuncoesVa, Vec<c_int>, std::fs::File)> {
        let mostrar: VaMostrarDrmFn = carrega(va_drm, b"vaGetDisplayDRM")?;
        let iniciar: VaIniciarFn = carrega(va, b"vaInitialize")?;
        let funcoes = FuncoesVa::carrega(va)?;
        let drm = Self::abre_no_drm(no_drm)?;
        let fd = std::os::unix::io::AsRawFd::as_raw_fd(&drm);
        // SAFETY: só cria o ecrã a partir do fd aberto; nada mais é tocado.
        let ecra = unsafe { mostrar(fd) };
        if ecra.is_null() {
            return None;
        }
        let mut maior = 0;
        let mut menor = 0;
        // SAFETY: ecrã válido recém-criado; os ints recebem a versão.
        if unsafe { iniciar(ecra, &mut maior, &mut menor) } != 0 {
            // SAFETY: ecrã criado acima; termina para não vazar.
            unsafe {
                (funcoes.terminar)(ecra);
            }
            return None;
        }
        let perfis = [
            VA_PROFILE_H264_MAIN,
            VA_PROFILE_H264_HIGH,
            VA_PROFILE_H264_CONSTRAINED_BASELINE,
        ]
        .into_iter()
        .filter(|perfil| tem_vld(&funcoes, ecra, *perfil))
        .collect::<Vec<_>>();
        if perfis.is_empty() {
            // SAFETY: ecrã inicializado; sem perfil H264 ele não serve.
            unsafe {
                (funcoes.terminar)(ecra);
            }
            return None;
        }
        Some((ecra, funcoes, perfis, drm))
    }

    /// O perfil VA do SPS (só entre os sondados com `VLD`).
    fn perfil_va(&self, sps: &Sps) -> Result<c_int, FalhaVa> {
        // `constraint_set1_flag` é o bit `0x40` do byte de restrições.
        escolhe_perfil(sps.perfil, sps.restricoes & 0x40 != 0, &self.perfis).etapa("perfil_va")
    }

    /// Garante sessão e DPB para o SPS atual (recomeça se a geometria ou
    /// o perfil mudaram no meio do fluxo).
    fn garantir_sessao(&mut self) -> Result<(), FalhaVa> {
        let (perfil, largura, altura) = {
            let sps = self
                .sps
                .as_ref()
                .ok_or(H264Error::Invalid("fatia sem SPS"))
                .etapa("sessao_sem_sps")?;
            let perfil = self.perfil_va(sps)?;
            let (largura, altura) = tamanho_codificado(sps);
            (perfil, largura, altura)
        };
        let igual = self
            .sessao
            .as_ref()
            .is_some_and(|s| s.perfil == perfil && s.largura == largura && s.altura == altura);
        if igual {
            return Ok(());
        }
        self.recomeca_fluxo();
        let funcoes = self.funcoes;
        let ecra = self.ecra;
        let mut atrib = VaConfigAttrib {
            tipo: VA_CONFIG_ATTRIB_RT_FORMAT,
            valor: 0,
        };
        // SAFETY: ecrã inicializado; `atrib` recebe os formatos do perfil.
        let st = unsafe { (funcoes.atribs)(ecra, perfil, VA_ENTRYPOINT_VLD, &mut atrib, 1) };
        if st != 0 {
            return Err(FalhaVa::va("vaGetConfigAttributes", st));
        }
        if atrib.valor & VA_RT_FORMAT_YUV420 == 0 {
            return Err(FalhaVa::passo("formato_yuv420", H264Error::Unsupported));
        }
        let suportados = atrib.valor;
        atrib.valor = VA_RT_FORMAT_YUV420;
        let mut config = VA_INVALID_ID;
        // SAFETY: perfil sondado com VLD; `config` recebe o id criado.
        let st = unsafe {
            (funcoes.cria_config)(ecra, perfil, VA_ENTRYPOINT_VLD, &mut atrib, 1, &mut config)
        };
        if st != 0 || config == VA_INVALID_ID {
            return Err(FalhaVa::va("vaCreateConfig", st).com_argumentos(format!(
                "perfil={perfil} entrypoint={VA_ENTRYPOINT_VLD} atrib_tipo={} atrib_valor={:#x} suportados={suportados:#x} n=1 config={config:#x}",
                atrib.tipo, atrib.valor,
            )));
        }
        let mut surfaces = vec![VA_INVALID_ID; N_SURFACES as usize];
        // SAFETY: config válido; o vetor recebe os ids das surfaces.
        let st = unsafe {
            (funcoes.cria_surfaces)(
                ecra,
                VA_RT_FORMAT_YUV420,
                largura,
                altura,
                surfaces.as_mut_ptr(),
                N_SURFACES,
                std::ptr::null_mut(),
                0,
            )
        };
        if st != 0 || surfaces.contains(&VA_INVALID_ID) {
            // SAFETY: config criado acima; desfaz para não vazar.
            unsafe {
                (funcoes.destroi_config)(ecra, config);
            }
            return Err(FalhaVa::va("vaCreateSurfaces", st).com_argumentos(format!(
                "formato={VA_RT_FORMAT_YUV420:#x} {largura}x{altura} n={N_SURFACES} ids=[{}]",
                texto_ids(&surfaces),
            )));
        }
        let mut contexto = VA_INVALID_ID;
        // SAFETY: config e surfaces válidos; `contexto` recebe o id.
        let st = unsafe {
            (funcoes.cria_contexto)(
                ecra,
                config,
                largura as c_int,
                altura as c_int,
                VA_PROGRESSIVE,
                surfaces.as_mut_ptr(),
                N_SURFACES as c_int,
                &mut contexto,
            )
        };
        if st != 0 || contexto == VA_INVALID_ID {
            // SAFETY: objetos criados acima; desfaz na ordem reversa.
            unsafe {
                (funcoes.destroi_surfaces)(ecra, surfaces.as_mut_ptr(), N_SURFACES as c_int);
                (funcoes.destroi_config)(ecra, config);
            }
            return Err(FalhaVa::va("vaCreateContext", st).com_argumentos(format!(
                "config={config:#x} {largura}x{altura} flag={VA_PROGRESSIVE} n={N_SURFACES} ids=[{}] contexto={contexto:#x}",
                texto_ids(&surfaces),
            )));
        }
        let livres = surfaces.clone();
        self.sessao = Some(Sessao {
            perfil,
            largura,
            altura,
            config,
            contexto,
            surfaces,
            livres,
        });
        let sps = self
            .sps
            .as_ref()
            .ok_or(H264Error::Invalid("SPS sumiu"))
            .etapa("sessao_sem_sps")?;
        self.dpb = Some(Dpb::novo(sps));
        Ok(())
    }

    /// Drena a DPB para a fila e derruba sessão e DPB (troca de SPS).
    fn recomeca_fluxo(&mut self) {
        if let Some(dpb) = self.dpb.as_mut() {
            let (saidas, _) = dpb.drena();
            // As surfaces caem junto com a sessão; o pool recomeça zerado.
            self.fila.extend(saidas.into_iter().map(|s| s.quadro));
        }
        self.dpb = None;
        if let Some(sessao) = self.sessao.take() {
            self.destroi_sessao(&sessao);
        }
    }

    /// Destroi config, contexto e surfaces (ordem reversa da criação).
    fn destroi_sessao(&self, sessao: &Sessao) {
        let funcoes = self.funcoes;
        // SAFETY: ids criados nesta sessão; teardown é melhor esforço.
        unsafe {
            (funcoes.destroi_contexto)(self.ecra, sessao.contexto);
            (funcoes.destroi_surfaces)(
                self.ecra,
                sessao.surfaces.as_ptr().cast_mut(),
                sessao.surfaces.len() as c_int,
            );
            (funcoes.destroi_config)(self.ecra, sessao.config);
        }
    }

    /// Devolve uma surface ao pool (caminho de erro do envio/leitura).
    fn devolve_surface(&mut self, surface: u32) {
        if let Some(sessao) = self.sessao.as_mut() {
            sessao.livres.push(surface);
        }
    }
}

/// Os ids VA em texto (puro, testado sem GPU): uma linha com os ids
/// em decimal, como a sonda C imprime (`%u`) — id 0 é válido, só
/// `u32::MAX` (`VA_INVALID_ID`) indica falha.
fn texto_ids(ids: &[u32]) -> String {
    ids.iter()
        .map(std::string::ToString::to_string)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Tamanho codificado do SPS (puro, testado sem GPU): macroblocos ×
/// 16 em cada eixo — é ele que dimensiona surfaces, contexto e a imagem
/// de leitura, nunca o visível com crop. Só progressivo chega aqui
/// (`frame_mbs_only`, barrado no parse), então a altura não dobra.
fn tamanho_codificado(sps: &Sps) -> (u32, u32) {
    (sps.mb_largura * 16, sps.mb_altura * 16)
}

/// O perfil VA do `profile_idc` (puro, testado sem GPU): só entre os
/// sondados com `VLD`. Main(77) e High(100) são exatos; Baseline(66
/// com `constraint_set1`) prefere o perfil contido e cai para o Main,
/// e a Baseline plena prefere o Main e cai para o contido (nos dois
/// casos o outro decodifica o subconjunto, sem FMO/ASO já barrados).
fn escolhe_perfil(perfil_sps: u8, contido: bool, perfis: &[c_int]) -> Result<c_int, H264Error> {
    let tem = |perfil| perfis.contains(&perfil);
    match perfil_sps {
        77 if tem(VA_PROFILE_H264_MAIN) => Ok(VA_PROFILE_H264_MAIN),
        100 if tem(VA_PROFILE_H264_HIGH) => Ok(VA_PROFILE_H264_HIGH),
        66 if contido && tem(VA_PROFILE_H264_CONSTRAINED_BASELINE) => {
            Ok(VA_PROFILE_H264_CONSTRAINED_BASELINE)
        }
        66 if !contido && tem(VA_PROFILE_H264_MAIN) => Ok(VA_PROFILE_H264_MAIN),
        66 if tem(VA_PROFILE_H264_CONSTRAINED_BASELINE) => Ok(VA_PROFILE_H264_CONSTRAINED_BASELINE),
        66 if tem(VA_PROFILE_H264_MAIN) => Ok(VA_PROFILE_H264_MAIN),
        _ => Err(H264Error::Unsupported),
    }
}

/// Se o perfil tem `VAEntrypointVLD` no nó (`false` em qualquer falha).
fn tem_vld(funcoes: &FuncoesVa, ecra: *mut c_void, perfil: c_int) -> bool {
    // SAFETY: ecrã inicializado; só pergunta o teto da lista.
    let max = unsafe { (funcoes.max_entrypoints)(ecra) };
    if max <= 0 || max > 1024 {
        return false;
    }
    let mut lista: Vec<c_int> = vec![0; max as usize];
    let mut n = 0;
    // SAFETY: buffer com `max` entradas, como o driver espera.
    let st = unsafe { (funcoes.entrypoints)(ecra, perfil, lista.as_mut_ptr(), &mut n) };
    if st != 0 || n <= 0 {
        return false;
    }
    lista
        .iter()
        .take(n.min(max) as usize)
        .any(|e| *e == VA_ENTRYPOINT_VLD)
}

impl VaapiDecoder {
    /// Decodifica a access unit no hardware: `Some` com o primeiro quadro
    /// pronto (ordem de apresentação), `None` quando consumiu e precisa de
    /// mais dados. Qualquer falha cai em `Unsupported` (uma vez: quem
    /// chama troca para o programa de vez) — mas o motivo interno é
    /// registrado, avisado no log e, com `TALUNE_VAAPI_TRACE=1`, impresso.
    fn decode(&mut self, au: &[u8]) -> Result<Option<Frame>, DecodeError> {
        match self.decode_interno(au) {
            Ok(pronto) => {
                self.ultimo_motivo = None;
                Ok(pronto)
            }
            Err(falha) => {
                self.ultimo_motivo = Some(falha.motivo.clone());
                log::warn!(target: "talune_app::perf", "vaapi: {} [{:?}]", falha.motivo, falha.erro);
                if std::env::var("TALUNE_VAAPI_TRACE").as_deref() == Ok("1") {
                    eprintln!("[talune vaapi] {} [{:?}]", falha.motivo, falha.erro);
                }
                Err(H264Error::Unsupported)
            }
        }
    }

    /// Texto do último motivo (p/ o pânico do teste de equivalência).
    #[allow(dead_code)]
    fn motivo_texto(&self) -> String {
        match self.ultimo_motivo.as_ref() {
            Some(motivo) => motivo.to_string(),
            None => "sem motivo registrado".to_string(),
        }
    }

    /// O decode com o erro interno (mapeado para `Unsupported` acima).
    fn decode_interno(&mut self, au: &[u8]) -> Result<Option<Frame>, FalhaVa> {
        let nals = divide_nals(au);
        if nals.is_empty() {
            return Ok(None);
        }
        // Parâmetros primeiro (a AU 0 traz SPS/PPS + IDR juntos). O SPS
        // novo só recomeça o fluxo se a geometria/perfil mudou (o SPS
        // repetido do 2º IDR é idêntico e mantém DPB e sessão).
        for nal in &nals {
            match nal.tipo {
                NAL_SPS => {
                    let rbsp = tira_emulation_prevention(&nal.bytes[1..]);
                    let novo = parse_sps(&rbsp).etapa("parse_sps")?;
                    let mudou = self.sps.as_ref().is_none_or(|atual| {
                        atual.perfil != novo.perfil
                            || atual.mb_largura != novo.mb_largura
                            || atual.mb_altura != novo.mb_altura
                            || atual.num_ref_frames != novo.num_ref_frames
                            || atual.poc_tipo != novo.poc_tipo
                            || atual.log2_max_frame_num != novo.log2_max_frame_num
                            || atual.max_reorder != novo.max_reorder
                    });
                    if mudou {
                        self.recomeca_fluxo();
                    }
                    self.sps = Some(novo);
                }
                NAL_PPS => {
                    let rbsp = tira_emulation_prevention(&nal.bytes[1..]);
                    let sps = self
                        .sps
                        .as_ref()
                        .ok_or(H264Error::Invalid("PPS antes do SPS"))
                        .etapa("pps_sem_sps")?;
                    self.pps = Some(parse_pps(&rbsp, sps).etapa("parse_pps")?);
                }
                _ => {}
            }
        }
        // Fatias da AU (em geral uma só; várias valem se do mesmo quadro).
        let fatias_nal: Vec<&NalCru> = nals.iter().filter(|n| (1..=5).contains(&n.tipo)).collect();
        if fatias_nal.is_empty() {
            return Ok(None);
        }
        let (sps, pps) = match (self.sps.as_ref(), self.pps.as_ref()) {
            (Some(sps), Some(pps)) if pps.sps_id == sps.id => (sps, pps),
            _ => {
                return Err(FalhaVa::passo(
                    "parametros",
                    H264Error::Invalid("fatia sem parâmetros"),
                ));
            }
        };
        let mut cabecalhos = Vec::with_capacity(fatias_nal.len());
        let mut quadro_de = None;
        for nal in &fatias_nal {
            let eh_idr = nal.tipo == NAL_IDR;
            let rbsp = tira_emulation_prevention(&nal.bytes[1..]);
            let fatia = parse_fatia(&rbsp, sps, pps, nal.ref_idc, eh_idr).etapa("parse_fatia")?;
            if fatia.pps_id != pps.id {
                // Vários PPS no fluxo: o programa cobre.
                return Err(FalhaVa::passo("pps_trocado", H264Error::Unsupported));
            }
            let chave = (fatia.frame_num, eh_idr, nal.ref_idc);
            match quadro_de {
                None => quadro_de = Some(chave),
                Some(anterior) if anterior == chave => {}
                // Dois quadros numa AU só: o programa cobre.
                _ => return Err(FalhaVa::passo("dois_quadros_au", H264Error::Unsupported)),
            }
            cabecalhos.push(fatia);
        }
        let primeira = &cabecalhos[0];
        if primeira.primeiro_mb != 0 {
            // Continuação de quadro fatiado em outra AU (Annex B com várias
            // fatias por quadro, dividido pelo app): o programa cobre.
            return Err(FalhaVa::passo("fatia_continuada", H264Error::Unsupported));
        }
        let idr = fatias_nal[0].tipo == NAL_IDR;
        let ref_idc = fatias_nal[0].ref_idc;
        self.garantir_sessao()?;
        // POC e listas antes de enviar (a DPB existe após a sessão).
        let poc = self
            .dpb
            .as_mut()
            .ok_or(H264Error::Invalid("DPB sem sessão"))
            .etapa("dpb_poc")?
            .calcula_poc(primeira, idr, ref_idc);
        let listas = {
            let dpb = self
                .dpb
                .as_ref()
                .ok_or(H264Error::Invalid("DPB sem sessão"))
                .etapa("dpb_listas")?;
            cabecalhos
                .iter()
                .map(|f| dpb.listas_ref(f, poc))
                .collect::<Vec<_>>()
        };
        let refs = self
            .dpb
            .as_ref()
            .ok_or(H264Error::Invalid("DPB sem sessão"))
            .etapa("dpb_refs")?
            .refs_curtas(primeira.frame_num);
        let alvo = self
            .sessao
            .as_mut()
            .ok_or(H264Error::Invalid("sessão sumiu"))
            .etapa("sessao_alvo")?
            .livres
            .pop()
            .ok_or(H264Error::Invalid("pool de surfaces esgotado"))
            .etapa("pool_surfaces")?;
        // Parâmetros (puros): a VA recebe os NALs intactos, com o byte de
        // cabeçalho e a prevenção de emulação originais.
        let (pic_param, iq, slice_params) = {
            let sps = self
                .sps
                .as_ref()
                .ok_or(H264Error::Invalid("SPS sumiu"))
                .etapa("parametros_sps")?;
            let pps = self
                .pps
                .as_ref()
                .ok_or(H264Error::Invalid("PPS sumiu"))
                .etapa("parametros_pps")?;
            let pic_param = monta_pic_param(sps, pps, primeira, ref_idc, poc, alvo, &refs);
            let iq = monta_iq(sps, pps);
            let mut slice_params = Vec::with_capacity(cabecalhos.len());
            for ((fatia, (l0, l1)), nal) in
                cabecalhos.iter().zip(listas.iter()).zip(fatias_nal.iter())
            {
                slice_params.push(monta_slice_param(fatia, l0, l1, nal.bytes)?);
            }
            (pic_param, iq, slice_params)
        };
        let dados: Vec<(&VaSliceParamH264, &[u8])> = slice_params
            .iter()
            .zip(fatias_nal.iter())
            .map(|(param, nal)| (param, nal.bytes))
            .collect();
        let funcoes = self.funcoes;
        let ecra = self.ecra;
        let contexto = self
            .sessao
            .as_ref()
            .ok_or(H264Error::Invalid("sessão sumiu"))
            .etapa("sessao_contexto")?
            .contexto;
        if let Err(erro) = envia_quadro(funcoes, ecra, contexto, alvo, &pic_param, &iq, &dados) {
            self.devolve_surface(alvo);
            return Err(erro);
        }
        let quadro = match self.le_quadro(alvo) {
            Ok(quadro) => quadro,
            Err(erro) => {
                self.devolve_surface(alvo);
                return Err(erro);
            }
        };
        let resultado = self
            .dpb
            .as_mut()
            .ok_or(H264Error::Invalid("DPB sem sessão"))
            .etapa("dpb_insere")?
            .insere(primeira, idr, ref_idc, poc, quadro, alvo)
            .etapa("dpb_insere");
        match resultado {
            Ok((saidas, livres)) => {
                if let Some(sessao) = self.sessao.as_mut() {
                    sessao.livres.extend(livres);
                }
                // IDR com descarte limpa a fila (o anterior não sai).
                if idr
                    && matches!(
                        &primeira.marcacao,
                        bitstream::Marcacao::Idr {
                            descarta_anteriores: true
                        }
                    )
                {
                    self.fila.clear();
                }
                self.fila.extend(saidas.into_iter().map(|s| s.quadro));
                Ok(self.fila.pop_front())
            }
            Err(erro) => {
                self.devolve_surface(alvo);
                Err(erro)
            }
        }
    }

    /// Lê a surface decodificada como NV12 e converte para BGR (só o
    /// retângulo visível — o crop do SPS é respeitado).
    fn le_quadro(&self, surface: u32) -> Result<Frame, FalhaVa> {
        let sps = self
            .sps
            .as_ref()
            .ok_or(H264Error::Invalid("leitura sem SPS"))
            .etapa("leitura_sem_sps")?;
        let (vis_esq, vis_topo) = (sps.crop[0] as usize, sps.crop[2] as usize);
        let (largura, altura) = (sps.largura as usize, sps.altura as usize);
        let funcoes = self.funcoes;
        let ecra = self.ecra;
        let mut guarda = GuardaVa::novo(funcoes, ecra);
        // Deriva a imagem da surface (zero cópia no driver); fora do NV12
        // ou com falha, tenta o `vaGetImage` com formato NV12.
        // SAFETY: `VaImage` é só inteiros; zero é estado inicial válido.
        let mut imagem: VaImage = unsafe { std::mem::zeroed() };
        // SAFETY: surface desta sessão; `imagem` recebe a descrição.
        let st = unsafe { (funcoes.deriva_imagem)(ecra, surface, &mut imagem) };
        let imagem = if st == 0
            && imagem.image_id != VA_INVALID_ID
            && imagem.format.fourcc == VA_FOURCC_NV12
        {
            imagem
        } else {
            if st == 0 && imagem.image_id != VA_INVALID_ID {
                // SAFETY: imagem derivada acima; desfaz antes da outra via.
                unsafe {
                    (funcoes.destroi_imagem)(ecra, imagem.image_id);
                }
            }
            self.pega_imagem_nv12(surface)?
        };
        if imagem.num_planes < 2 || imagem.buf == VA_INVALID_ID {
            return Err(FalhaVa::passo(
                "imagem_sem_nv12",
                H264Error::Invalid("imagem VA sem planos NV12"),
            ));
        }
        guarda.imagem = Some(imagem.image_id);
        guarda.mapeado = Some(imagem.buf);
        let mut ptr: *mut c_void = std::ptr::null_mut();
        // SAFETY: buf da imagem válida; `ptr` recebe o mapeamento.
        let st = unsafe { (funcoes.mapeia)(ecra, imagem.buf, &mut ptr) };
        if st != 0 || ptr.is_null() {
            return Err(FalhaVa::va("vaMapBuffer", st));
        }
        // Tudo que o driver devolve é suspeito: contas checadas e fatias
        // limitadas pelo `data_size` (o `nv12_to_bgr` tolera o resto).
        let total = imagem.data_size as usize;
        let off_y = imagem.offsets[0] as usize;
        let off_uv = imagem.offsets[1] as usize;
        let passo = imagem.pitches[0] as usize;
        let passo_uv = imagem.pitches[1] as usize;
        if passo == 0 || passo_uv == 0 {
            return Err(FalhaVa::passo(
                "passo_nv12",
                H264Error::Invalid("passo NV12 zerado"),
            ));
        }
        // SAFETY: mapeado agora, com `data_size` bytes válidos.
        let dados: &[u8] = unsafe { std::slice::from_raw_parts(ptr as *const u8, total) };
        let ini_y = off_y
            .checked_add(
                vis_topo
                    .checked_mul(passo)
                    .ok_or(H264Error::Invalid("passo estoura"))
                    .etapa("nv12_corte")?,
            )
            .and_then(|base| base.checked_add(vis_esq))
            .ok_or(H264Error::Invalid("crop sai da imagem"))
            .etapa("nv12_corte")?;
        let ini_uv = off_uv
            .checked_add(
                (vis_topo / 2)
                    .checked_mul(passo_uv)
                    .ok_or(H264Error::Invalid("passo estoura"))
                    .etapa("nv12_corte")?,
            )
            .and_then(|base| base.checked_add((vis_esq / 2) * 2))
            .ok_or(H264Error::Invalid("crop sai da imagem"))
            .etapa("nv12_corte")?;
        let y = dados
            .get(ini_y..)
            .ok_or(H264Error::Invalid("Y fora da imagem"))
            .etapa("nv12_corte")?;
        let uv = dados
            .get(ini_uv..)
            .ok_or(H264Error::Invalid("UV fora da imagem"))
            .etapa("nv12_corte")?;
        // O retângulo visível inteiro tem que caber no mapeado (sem isso o
        // enchimento padrão do `nv12_to_bgr` pintaria lixo em silêncio).
        let fim_y = ini_y
            .checked_add(
                (altura - 1)
                    .checked_mul(passo)
                    .ok_or(H264Error::Invalid("NV12 curto"))
                    .etapa("nv12_corte")?,
            )
            .and_then(|base| base.checked_add(largura))
            .ok_or(H264Error::Invalid("NV12 curto"))
            .etapa("nv12_corte")?;
        let fim_uv = ini_uv
            .checked_add(
                ((altura - 1) / 2)
                    .checked_mul(passo_uv)
                    .ok_or(H264Error::Invalid("NV12 curto"))
                    .etapa("nv12_corte")?,
            )
            .and_then(|base| base.checked_add(largura))
            .ok_or(H264Error::Invalid("NV12 curto"))
            .etapa("nv12_corte")?;
        if fim_y > total || fim_uv > total {
            return Err(FalhaVa::passo(
                "nv12_corte",
                H264Error::Invalid("NV12 curto para o visível"),
            ));
        }
        let rgb = nv12_to_bgr(y, uv, largura, altura, passo, passo_uv);
        Ok(Frame {
            width: largura as u32,
            height: altura as u32,
            rgb,
        })
    }

    /// Puxa a surface para uma imagem NV12 via `vaGetImage` (reserva do
    /// `vaDeriveImage`).
    fn pega_imagem_nv12(&self, surface: u32) -> Result<VaImage, FalhaVa> {
        let funcoes = self.funcoes;
        let ecra = self.ecra;
        // SAFETY: ecrã inicializado; só pergunta o teto da lista.
        let max = unsafe { (funcoes.max_formatos)(ecra) };
        if max <= 0 || max > 1024 {
            return Err(FalhaVa::passo("formatos_va", H264Error::Unsupported));
        }
        let mut formatos = vec![VaImageFormat::default(); max as usize];
        let mut n = 0;
        // SAFETY: buffer com `max` entradas, como o driver espera.
        let st = unsafe { (funcoes.formatos)(ecra, formatos.as_mut_ptr(), &mut n) };
        if st != 0 || n <= 0 {
            return Err(FalhaVa::va("vaQueryImageFormats", st));
        }
        let mut formato = formatos
            .iter()
            .take(n.min(max) as usize)
            .find(|f| f.fourcc == VA_FOURCC_NV12)
            .copied()
            .ok_or(H264Error::Unsupported)
            .etapa("formato_nv12")?;
        let (sps_largura, sps_altura) = {
            let sps = self
                .sps
                .as_ref()
                .ok_or(H264Error::Invalid("leitura sem SPS"))
                .etapa("leitura_sem_sps")?;
            tamanho_codificado(sps)
        };
        // SAFETY: `VaImage` é só inteiros; zero é estado inicial válido.
        let mut imagem: VaImage = unsafe { std::mem::zeroed() };
        // SAFETY: formato suportado; `imagem` recebe a descrição.
        let st = unsafe {
            (funcoes.cria_imagem)(
                ecra,
                &mut formato,
                sps_largura as c_int,
                sps_altura as c_int,
                &mut imagem,
            )
        };
        if st != 0 || imagem.image_id == VA_INVALID_ID {
            return Err(FalhaVa::va("vaCreateImage", st));
        }
        // SAFETY: surface e imagem desta sessão; lê o retângulo codificado.
        let st = unsafe {
            (funcoes.pega_imagem)(
                ecra,
                surface,
                0,
                0,
                sps_largura,
                sps_altura,
                imagem.image_id,
            )
        };
        if st != 0 {
            // SAFETY: imagem criada acima; desfaz para não vazar.
            unsafe {
                (funcoes.destroi_imagem)(ecra, imagem.image_id);
            }
            return Err(FalhaVa::va("vaGetImage", st));
        }
        Ok(imagem)
    }

    /// Drena a fila e a DPB em ordem de apresentação (`None` no fim).
    fn flush(&mut self) -> Result<Option<Frame>, H264Error> {
        if let Some(quadro) = self.fila.pop_front() {
            return Ok(Some(quadro));
        }
        let Some(dpb) = self.dpb.as_mut() else {
            return Ok(None);
        };
        let (saidas, livres) = dpb.drena();
        if let Some(sessao) = self.sessao.as_mut() {
            sessao.livres.extend(livres);
        }
        self.fila.extend(saidas.into_iter().map(|s| s.quadro));
        Ok(self.fila.pop_front())
    }
}

impl Drop for VaapiDecoder {
    fn drop(&mut self) {
        if let Some(sessao) = self.sessao.take() {
            self.destroi_sessao(&sessao);
        }
        if !self.ecra.is_null() {
            // SAFETY: o ecrã veio do `vaGetDisplayDRM` válido; o dono termina aqui.
            unsafe {
                (self.funcoes.terminar)(self.ecra);
            }
        }
    }
}

/// Envia um quadro (parâmetros + fatias) e espera a GPU terminar (com
/// timeout quando o driver tem `vaSyncSurface2`, para nunca travar).
fn envia_quadro(
    funcoes: FuncoesVa,
    ecra: *mut c_void,
    contexto: u32,
    alvo: u32,
    pic: &VaPicParamH264,
    iq: &VaIqMatrixH264,
    fatias: &[(&VaSliceParamH264, &[u8])],
) -> Result<(), FalhaVa> {
    /// Timeout do sync em nanossegundos (10 s: folgado até sob carga).
    const SYNC_TIMEOUT_NS: u64 = 10_000_000_000;
    let mut guarda = GuardaVa::novo(funcoes, ecra);
    let cria = |etapa: &'static str,
                tipo: c_int,
                dados: *const c_void,
                tamanho: usize|
     -> Result<u32, FalhaVa> {
        let mut id = VA_INVALID_ID;
        let tamanho = u32::try_from(tamanho)
            .map_err(|_| H264Error::Invalid("buffer longo demais"))
            .etapa("buffer_tamanho")?;
        // SAFETY: contexto válido; copia `tamanho` bytes de `dados`.
        let st = unsafe {
            (funcoes.cria_buffer)(ecra, contexto, tipo, tamanho, 1, dados.cast_mut(), &mut id)
        };
        if st != 0 || id == VA_INVALID_ID {
            Err(FalhaVa::va(etapa, st))
        } else {
            Ok(id)
        }
    };
    guarda.guarda_buffer(cria(
        "vaCreateBuffer/pic_param",
        VA_PICTURE_PARAM_BUFFER,
        std::ptr::from_ref(pic).cast(),
        size_of::<VaPicParamH264>(),
    )?);
    guarda.guarda_buffer(cria(
        "vaCreateBuffer/iq",
        VA_IQ_MATRIX_BUFFER,
        std::ptr::from_ref(iq).cast(),
        size_of::<VaIqMatrixH264>(),
    )?);
    for (param, dados) in fatias {
        if dados.is_empty() {
            return Err(FalhaVa::passo(
                "fatia_vazia",
                H264Error::Invalid("fatia vazia"),
            ));
        }
        guarda.guarda_buffer(cria(
            "vaCreateBuffer/slice_param",
            VA_SLICE_PARAM_BUFFER,
            std::ptr::from_ref(*param).cast(),
            size_of::<VaSliceParamH264>(),
        )?);
        guarda.guarda_buffer(cria(
            "vaCreateBuffer/slice_data",
            VA_SLICE_DATA_BUFFER,
            dados.as_ptr().cast(),
            dados.len(),
        )?);
    }
    // SAFETY: contexto e surface desta sessão; abre o envio do quadro.
    let st = unsafe { (funcoes.comeca_quadro)(ecra, contexto, alvo) };
    if st != 0 {
        return Err(FalhaVa::va("vaBeginPicture", st));
    }
    // SAFETY: buffers criados acima e ainda válidos.
    let st = unsafe {
        (funcoes.envia_quadro)(
            ecra,
            contexto,
            guarda.buffers.as_mut_ptr(),
            guarda.buffers.len() as c_int,
        )
    };
    if st != 0 {
        return Err(FalhaVa::va("vaRenderPicture", st));
    }
    // SAFETY: quadro aberto acima; fecha e dispara a decodificação.
    let st = unsafe { (funcoes.termina_quadro)(ecra, contexto) };
    if st != 0 {
        return Err(FalhaVa::va("vaEndPicture", st));
    }
    // SAFETY: surface enviada acima; espera a GPU terminar.
    let st = match funcoes.sincroniza2 {
        Some(sincroniza2) => unsafe { sincroniza2(ecra, alvo, SYNC_TIMEOUT_NS) },
        None => unsafe { (funcoes.sincroniza)(ecra, alvo) },
    };
    if st != 0 {
        return Err(FalhaVa::va("vaSyncSurface", st));
    }
    Ok(())
    // A guarda destrói os buffers aqui (após o sync — a GPU terminou).
}

/// Os bits de `seq_fields` (ordem e larguras do `va.h`, libva 2.24:
/// chroma 0-1, residual 2, gaps 3, frame_mbs_only 4, mb_adaptive 5,
/// direct_8x8 6, MinLuma 7, log2_frame 8-11, poc_tipo 12-13, log2_poc
/// 14-17, delta_zero 18).
fn seq_bits(sps: &Sps) -> u32 {
    let mut v = 1u32; // chroma_format_idc = 1 (4:2:0)
    // bit 2 residual_colour_transform_flag fica zerado (só 4:2:0 chega aqui).
    v |= (sps.gaps_ok as u32) << 3;
    v |= 1 << 4; // frame_mbs_only_flag
    // bit 5 mb_adaptive_frame_field_flag fica zerado (sem entrelaçado).
    v |= (sps.direct_8x8 as u32) << 6;
    v |= ((sps.nivel >= 31) as u32) << 7; // MinLumaBiPredSize8x8 (A.3.3.2)
    v |= (sps.log2_max_frame_num - 4) << 8;
    v |= (sps.poc_tipo as u32) << 12;
    if sps.poc_tipo == 0 {
        v |= (sps.log2_max_poc_lsb - 4) << 14;
    }
    if sps.poc_tipo == 1 {
        v |= (sps.delta_poc_zero as u32) << 18;
    }
    v
}

/// Os bits de `pic_fields` (ordem e larguras do `va.h`, libva 2.24:
/// cabac 0, ponderada 1, bipred_idc 2-3, transform_8x8 4, field_pic 5,
/// intra_restrita 6, ordem 7, deblocking 8, redundante 9, ref 10).
fn pic_bits(pps: &Pps, ref_idc: u8) -> u32 {
    let mut v = pps.cabac as u32;
    v |= (pps.pred_ponderada as u32) << 1;
    v |= (pps.bipred_ponderado as u32) << 2;
    v |= (pps.transform_8x8 as u32) << 4;
    // bit 5 field_pic_flag fica zerado (só progressivo chega aqui).
    v |= (pps.intra_restrita as u32) << 6;
    v |= (pps.ordem_pic_presente as u32) << 7;
    v |= (pps.deblocking_presente as u32) << 8;
    v |= (pps.redundante_presente as u32) << 9;
    v |= ((ref_idc != 0) as u32) << 10; // reference_pic_flag
    v
}

/// Monta o parâmetro da imagem (puro, testado sem GPU).
fn monta_pic_param(
    sps: &Sps,
    pps: &Pps,
    fatia: &Fatia,
    ref_idc: u8,
    poc: i32,
    alvo: u32,
    refs: &[FotoRef],
) -> VaPicParamH264 {
    // O `CurrPic` vai como curto prazo mesmo sem referência: o ffmpeg
    // envia `flags = SHORT_TERM` nas 22 imagens do trace (a honestidade
    // sobre "é ref?" fica no bit `reference_pic_flag` do `pic_fields`).
    let curr_pic = VaPictureH264::curta(alvo, fatia.frame_num, poc);
    let mut refs_param = [VaPictureH264::invalida(); 16];
    for (slot, r) in refs_param.iter_mut().zip(refs.iter().take(16)) {
        *slot = VaPictureH264::curta(r.surface, r.frame_num, r.poc);
    }
    VaPicParamH264 {
        curr_pic,
        refs: refs_param,
        pic_w_mbs_minus1: (sps.mb_largura - 1) as u16,
        pic_h_mbs_minus1: (sps.mb_altura - 1) as u16,
        num_ref_frames: sps.num_ref_frames as u8,
        seq_fields: seq_bits(sps),
        pic_init_qp_minus26: pps.qp_init,
        pic_init_qs_minus26: pps.qs_init,
        chroma_qp_index_offset: pps.qp_croma,
        second_chroma_qp_index_offset: pps.qp_croma2,
        pic_fields: pic_bits(pps, ref_idc),
        frame_num: fatia.frame_num as u16,
        ..VaPicParamH264::default()
    }
}

/// Monta a matriz de quantização (a do PPS, senão a do SPS, senão plana).
fn monta_iq(sps: &Sps, pps: &Pps) -> VaIqMatrixH264 {
    let (m4, m8) = if pps.tem_scaling {
        (&pps.scaling_4x4, &pps.scaling_8x8)
    } else {
        (&sps.scaling_4x4, &sps.scaling_8x8)
    };
    VaIqMatrixH264 {
        scaling_4x4: *m4,
        scaling_8x8: *m8,
        va_reserved: [0; 4],
    }
}

/// Preenche os pesos do luma de uma lista (explícitos ou `2^denom`/0).
fn preenche_pesos_luma(
    flag: &mut u8,
    pesos_saida: &mut [i16; 32],
    offsets_saida: &mut [i16; 32],
    lista: &[PesoRef],
    padrao: i16,
) -> Result<(), FalhaVa> {
    *flag = lista.iter().any(|p| p.luma_explicito) as u8;
    for (i, slot) in pesos_saida.iter_mut().enumerate() {
        let (peso, offset) = match lista.get(i) {
            Some(p) if p.luma_explicito => (
                i16::try_from(p.peso_luma)
                    .map_err(|_| H264Error::Invalid("peso fora da faixa"))
                    .etapa("pesos")?,
                i16::try_from(p.offset_luma)
                    .map_err(|_| H264Error::Invalid("offset fora da faixa"))
                    .etapa("pesos")?,
            ),
            _ => (padrao, 0),
        };
        *slot = peso;
        offsets_saida[i] = offset;
    }
    Ok(())
}

/// Preenche os pesos do croma de uma lista (explícitos ou `2^denom`/0).
fn preenche_pesos_croma(
    flag: &mut u8,
    pesos_saida: &mut [[i16; 2]; 32],
    offsets_saida: &mut [[i16; 2]; 32],
    lista: &[PesoRef],
    padrao: i16,
) -> Result<(), FalhaVa> {
    *flag = lista.iter().any(|p| p.croma_explicito) as u8;
    for (i, slot) in pesos_saida.iter_mut().enumerate() {
        let (peso, offset) = match lista.get(i) {
            Some(p) if p.croma_explicito => (
                [
                    i16::try_from(p.peso_croma[0])
                        .map_err(|_| H264Error::Invalid("peso fora da faixa"))
                        .etapa("pesos")?,
                    i16::try_from(p.peso_croma[1])
                        .map_err(|_| H264Error::Invalid("peso fora da faixa"))
                        .etapa("pesos")?,
                ],
                [
                    i16::try_from(p.offset_croma[0])
                        .map_err(|_| H264Error::Invalid("offset fora da faixa"))
                        .etapa("pesos")?,
                    i16::try_from(p.offset_croma[1])
                        .map_err(|_| H264Error::Invalid("offset fora da faixa"))
                        .etapa("pesos")?,
                ],
            ),
            _ => ([padrao, padrao], [0, 0]),
        };
        *slot = peso;
        offsets_saida[i] = offset;
    }
    Ok(())
}

/// Se `nal[i]` é byte de prevenção de emulação (`03` após `00 00`).
fn eh_prevencao(nal: &[u8], i: usize) -> bool {
    i >= 3 && nal[i] == 3 && nal[i - 1] == 0 && nal[i - 2] == 0
}

/// Deslocamento em bits de `slice_data()` no NAL bruto, como o iHD
/// espera: conta o cabeçalho do NAL (8 bits) e os bytes de prevenção
/// de emulação do jeito que vão no buffer. O `bits_rbsp` vem do parse
/// (domínio sem prevenção); cada `03` antes dele soma 8 bits brutos.
fn deslocamento_bruto_bits(nal: &[u8], bits_rbsp: usize) -> usize {
    let mut brutos = 8usize; // o cabeçalho do NAL
    let mut faltam = bits_rbsp;
    let mut i = 1usize;
    while i < nal.len() && faltam >= 8 {
        // Prevenção soma bruto sem consumir RBSP; dado consome os dois.
        brutos += 8;
        if !eh_prevencao(nal, i) {
            faltam -= 8;
        }
        i += 1;
    }
    // Na fronteira (ou no meio) do byte, um `03` logo à frente ainda é
    // do cabeçalho bruto: o primeiro bit de `slice_data()` vem depois.
    while i < nal.len() && eh_prevencao(nal, i) {
        brutos += 8;
        i += 1;
    }
    if faltam > 0 && i < nal.len() {
        brutos += faltam;
    }
    brutos
}

/// Monta o parâmetro de uma fatia (puro, testado sem GPU): o NAL inteiro
/// (cabeçalho + prevenção originais) vai no buffer de dados, com o bit
/// inicial de `slice_data()` em `slice_data_bit_offset` (no domínio
/// bruto, ver [`deslocamento_bruto_bits`]).
fn monta_slice_param(
    fatia: &Fatia,
    l0: &[FotoRef],
    l1: &[FotoRef],
    nal: &[u8],
) -> Result<VaSliceParamH264, FalhaVa> {
    let mut ref_pic_list0 = [VaPictureH264::invalida(); 32];
    for (slot, r) in ref_pic_list0.iter_mut().zip(l0.iter()) {
        *slot = VaPictureH264::curta(r.surface, r.frame_num, r.poc);
    }
    let mut ref_pic_list1 = [VaPictureH264::invalida(); 32];
    for (slot, r) in ref_pic_list1.iter_mut().zip(l1.iter()) {
        *slot = VaPictureH264::curta(r.surface, r.frame_num, r.poc);
    }
    // Fatia I não usa refs: o ffmpeg envia `num_ref_idx_*_active_minus1
    // = 0` (o campo não significa nada sem lista; o padrão do PPS menos
    // 1 só vale em P/B).
    let (num_l0, num_l1) = if fatia.tipo == 2 {
        (0, 0)
    } else {
        ((fatia.num_ref_l0 - 1) as u8, (fatia.num_ref_l1 - 1) as u8)
    };
    let mut param = VaSliceParamH264 {
        slice_data_size: u32::try_from(nal.len())
            .map_err(|_| H264Error::Invalid("fatia longa demais"))
            .etapa("slice_param")?,
        slice_data_flag: VA_SLICE_DATA_FLAG_ALL,
        slice_data_bit_offset: u16::try_from(deslocamento_bruto_bits(nal, fatia.bits_cabecalho))
            .map_err(|_| H264Error::Invalid("cabeçalho longo demais"))
            .etapa("slice_param")?,
        first_mb_in_slice: u16::try_from(fatia.primeiro_mb)
            .map_err(|_| H264Error::Invalid("first_mb fora da faixa"))
            .etapa("slice_param")?,
        slice_type: fatia.tipo,
        direct_spatial: fatia.direta_espacial as u8,
        num_ref_l0: num_l0,
        num_ref_l1: num_l1,
        cabac_init_idc: fatia.cabac_init_idc,
        slice_qp_delta: fatia.qp_delta,
        disable_deblock: fatia.deblock_idc,
        slice_alpha: fatia.alfa_c0,
        slice_beta: fatia.beta,
        ref_pic_list0,
        ref_pic_list1,
        luma_log2_denom: fatia.pesos.denom_luma,
        chroma_log2_denom: fatia.pesos.denom_croma,
        ..VaSliceParamH264::default()
    };
    let pesos = &fatia.pesos;
    preenche_pesos_luma(
        &mut param.luma_weight_l0_flag,
        &mut param.luma_weight_l0,
        &mut param.luma_offset_l0,
        &pesos.l0,
        1i16 << pesos.denom_luma,
    )?;
    preenche_pesos_croma(
        &mut param.chroma_weight_l0_flag,
        &mut param.chroma_weight_l0,
        &mut param.chroma_offset_l0,
        &pesos.l0,
        1i16 << pesos.denom_croma,
    )?;
    preenche_pesos_luma(
        &mut param.luma_weight_l1_flag,
        &mut param.luma_weight_l1,
        &mut param.luma_offset_l1,
        &pesos.l1,
        1i16 << pesos.denom_luma,
    )?;
    preenche_pesos_croma(
        &mut param.chroma_weight_l1_flag,
        &mut param.chroma_weight_l1,
        &mut param.chroma_offset_l1,
        &pesos.l1,
        1i16 << pesos.denom_croma,
    )?;
    Ok(param)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cadeado dos testes que mexem em `TALUNE_VAAPI`: o ambiente é
    /// global ao processo, então esses testes rodam um de cada vez.
    static PORTA_VAAPI: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// Guarda o `TALUNE_VAAPI` durante o teste: prende o cadeado, fixa o
    /// valor pedido (ou preserva) e devolve o anterior ao soltar.
    struct GuardaVaapi {
        _cadeado: std::sync::MutexGuard<'static, ()>,
        antes: Option<String>,
        mexeu: bool,
    }

    impl GuardaVaapi {
        fn trava() -> Self {
            let cadeado = PORTA_VAAPI.lock().unwrap_or_else(|erro| erro.into_inner());
            let antes = std::env::var("TALUNE_VAAPI").ok();
            Self {
                _cadeado: cadeado,
                antes,
                mexeu: false,
            }
        }

        fn fixa(valor: &str) -> Self {
            let mut guarda = Self::trava();
            // SAFETY: com o cadeado preso, ninguém mais mexe na variável.
            unsafe { std::env::set_var("TALUNE_VAAPI", valor) };
            guarda.mexeu = true;
            guarda
        }
    }

    impl Drop for GuardaVaapi {
        fn drop(&mut self) {
            if !self.mexeu {
                return;
            }
            // SAFETY: ainda com o cadeado preso (campo sai depois).
            if let Some(valor) = self.antes.take() {
                unsafe { std::env::set_var("TALUNE_VAAPI", valor) };
            } else {
                unsafe { std::env::remove_var("TALUNE_VAAPI") };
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
            // Vermelho puro: Y=76, U=85, V=255 → RGB (255, 0, 0).
            (
                &[76, 76, 76, 76],
                &[85, 255],
                &[255, 0, 0, 255, 0, 0, 255, 0, 0, 255, 0, 0],
            ),
        ];
        for (y, uv, esperado) in casos {
            assert_eq!(nv12_to_bgr(y, uv, 2, 2, 2, 2), esperado.to_vec());
        }
    }

    #[test]
    fn nv12_to_bgr_respeita_stride() {
        // Largura 2 com passo 4: o enchimento após cada linha é ignorado.
        let y = [76u8, 76, 0xAA, 0xAA, 76, 76, 0xAA, 0xAA];
        let uv = [85u8, 255, 0xBB, 0xBB];
        let esperado = [255, 0, 0, 255, 0, 0, 255, 0, 0, 255, 0, 0];
        assert_eq!(nv12_to_bgr(&y, &uv, 2, 2, 4, 4), esperado.to_vec());
    }

    #[test]
    fn nv12_to_bgr_passo_uv_separado() {
        // Y 2x4 sem enchimento (passo 2), UV com passo 4 (2 usados + 2
        // de enchimento por linha): a segunda linha do UV prova o passo.
        let y = [76u8; 8];
        let uv = [85u8, 255, 0xBB, 0xBB, 128, 128, 0xCC, 0xCC];
        let vermelho = [255u8, 0, 0, 255, 0, 0];
        let cinza = [70u8, 70, 70, 70, 70, 70];
        let mut esperado = Vec::new();
        esperado.extend_from_slice(&vermelho);
        esperado.extend_from_slice(&vermelho);
        esperado.extend_from_slice(&cinza);
        esperado.extend_from_slice(&cinza);
        assert_eq!(nv12_to_bgr(&y, &uv, 2, 4, 2, 4), esperado);
    }

    /// Stub único dos símbolos da libva no decodificador falso: se um
    /// dia for chamado, o teste quebra em vez de pular para nulo.
    unsafe extern "C" fn stub_va() -> c_int {
        unreachable!("decodificador falso não chama a libva")
    }

    /// Símbolos falsos (todos apontam para o [`stub_va`]).
    fn funcoes_falsas() -> FuncoesVa {
        // SAFETY: endereço de código válido, nunca chamado; só preenche
        // a struct no teste de motivo.
        unsafe {
            let ponta = stub_va as *const ();
            FuncoesVa {
                terminar: std::mem::transmute::<*const (), VaTerminarFn>(ponta),
                max_entrypoints: std::mem::transmute::<*const (), VaMaxEntrypointsFn>(ponta),
                entrypoints: std::mem::transmute::<*const (), VaEntrypointsFn>(ponta),
                atribs: std::mem::transmute::<*const (), VaAtribsFn>(ponta),
                cria_config: std::mem::transmute::<*const (), VaCriaConfigFn>(ponta),
                destroi_config: std::mem::transmute::<*const (), VaDestroiConfigFn>(ponta),
                cria_surfaces: std::mem::transmute::<*const (), VaCriaSurfacesFn>(ponta),
                destroi_surfaces: std::mem::transmute::<*const (), VaDestroiSurfacesFn>(ponta),
                cria_contexto: std::mem::transmute::<*const (), VaCriaContextoFn>(ponta),
                destroi_contexto: std::mem::transmute::<*const (), VaDestroiContextoFn>(ponta),
                cria_buffer: std::mem::transmute::<*const (), VaCriaBufferFn>(ponta),
                destroi_buffer: std::mem::transmute::<*const (), VaDestroiBufferFn>(ponta),
                comeca_quadro: std::mem::transmute::<*const (), VaComecaQuadroFn>(ponta),
                envia_quadro: std::mem::transmute::<*const (), VaEnviaQuadroFn>(ponta),
                termina_quadro: std::mem::transmute::<*const (), VaTerminaQuadroFn>(ponta),
                sincroniza: std::mem::transmute::<*const (), VaSincronizaFn>(ponta),
                sincroniza2: None,
                deriva_imagem: std::mem::transmute::<*const (), VaDerivaImagemFn>(ponta),
                pega_imagem: std::mem::transmute::<*const (), VaPegaImagemFn>(ponta),
                cria_imagem: std::mem::transmute::<*const (), VaCriaImagemFn>(ponta),
                destroi_imagem: std::mem::transmute::<*const (), VaDestroiImagemFn>(ponta),
                max_formatos: std::mem::transmute::<*const (), VaMaxFormatosFn>(ponta),
                formatos: std::mem::transmute::<*const (), VaFormatosFn>(ponta),
                mapeia: std::mem::transmute::<*const (), VaMapeiaFn>(ponta),
                desmapeia: std::mem::transmute::<*const (), VaDesmapeiaFn>(ponta),
            }
        }
    }

    /// Um decodificador VA-API falso (sem GPU): só os caminhos que
    /// falham antes de qualquer chamada da libva são seguros nele (o
    /// resto cai no [`stub_va`]). `None` quando nem a libc abre.
    fn decodificador_falso() -> Option<VaapiDecoder> {
        let abre = || {
            ["libc.so.6", "libc.dylib", "libSystem.B.dylib"]
                .iter()
                .find_map(|nome| unsafe { libloading::Library::new(nome) }.ok())
        };
        // Qualquer arquivo legível serve de dono do `_drm` (nunca lido).
        let drm = std::fs::File::open(
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
        )
        .ok()?;
        Some(VaapiDecoder {
            _va: abre()?,
            _va_drm: abre()?,
            _drm: drm,
            funcoes: funcoes_falsas(),
            ecra: std::ptr::null_mut(),
            perfis: Vec::new(),
            sessao: None,
            sps: None,
            pps: None,
            dpb: None,
            fila: VecDeque::new(),
            ultimo_motivo: None,
        })
    }

    #[test]
    fn motivo_formata_etapa_e_status() {
        let chamada = MotivoVaapi {
            etapa: "vaCreateConfig",
            status: -1,
            detalhe: String::new(),
        };
        assert_eq!(chamada.to_string(), "vaCreateConfig (status VA -1)");
        let sintaxe = MotivoVaapi {
            etapa: "parse_sps",
            status: 0,
            detalhe: String::new(),
        };
        assert_eq!(sintaxe.to_string(), "parse_sps (status VA 0)");
    }

    #[test]
    fn texto_ids_imprime_como_a_sonda() {
        // Decimal como o `%u` da sonda C; o 0 aparece (id válido).
        assert_eq!(texto_ids(&[0, 1, 42]), "0 1 42");
        assert_eq!(texto_ids(&[VA_INVALID_ID]), "4294967295");
        assert_eq!(texto_ids(&[]), "");
    }

    #[test]
    fn motivo_com_argumentos_mostra_no_texto() {
        // O motivo da sessão carrega os argumentos da chamada que
        // falhou, para o diff contra a sonda C (orquestrador roda a GPU).
        let falha =
            FalhaVa::va("vaCreateContext", 2).com_argumentos("config=1 640x640 flag=1 n=20");
        assert_eq!(
            falha.motivo.to_string(),
            "vaCreateContext (status VA 2) [config=1 640x640 flag=1 n=20]"
        );
    }

    #[test]
    fn decode_falho_registra_motivo_sem_gpu() {
        // Fatia sem parâmetros: falha no parse, antes de qualquer chamada
        // da libva — segura no decodificador falso. O erro público segue
        // `Unsupported` (a queda para o programa não muda); o motivo
        // interno diz a etapa.
        let mut falso = match decodificador_falso() {
            Some(falso) => falso,
            None => {
                eprintln!("SKIP decode_falho_registra_motivo: sem libc");
                return;
            }
        };
        assert!(falso.ultimo_motivo.is_none());
        let au = [0, 0, 0, 1, 0x41, 0xAA, 0xBB];
        let erro = falso.decode(&au).unwrap_err();
        assert_eq!(erro, H264Error::Unsupported);
        let motivo = falso
            .ultimo_motivo
            .clone()
            .expect("falha registra o motivo");
        assert_eq!(motivo.etapa, "parametros");
        assert_eq!(motivo.status, 0);
        assert!(falso.motivo_texto().contains("parametros"));
    }

    #[test]
    fn constantes_da_sessao_igualam_o_va_h() {
        // Os números que a sessão passa à libva, travados contra o
        // `va.h` da libva 2.24 (e contra a sonda C `.sdd-out/va-probe-ref.c`).
        assert_eq!(VA_PROFILE_H264_CONSTRAINED_BASELINE, 13);
        assert_eq!(VA_PROFILE_H264_MAIN, 6);
        assert_eq!(VA_PROFILE_H264_HIGH, 7);
        assert_eq!(VA_ENTRYPOINT_VLD, 1);
        assert_eq!(VA_PROGRESSIVE, 0x1);
        assert_eq!(VA_RT_FORMAT_YUV420, 0x1);
        assert_eq!(VA_CONFIG_ATTRIB_RT_FORMAT, 0);
        assert_eq!(VA_INVALID_ID, 0xffff_ffff);
    }

    #[test]
    fn va_config_attrib_espelha_o_va_h() {
        // `VAConfigAttrib` do `va.h` (libva 2.24): `{ VAConfigAttribType
        // tipo; uint32_t valor; }` — 8 bytes, com o valor no offset 4,
        // onde o driver escreve. Com `usize` a struct tinha 16 bytes e a
        // leitura do `VA_RT_FORMAT_YUV420` vinha zerada (sessão nunca
        // criada, verificado na GPU real).
        assert_eq!(size_of::<VaConfigAttrib>(), 8);
        assert_eq!(std::mem::offset_of!(VaConfigAttrib, valor), 4);
        assert_eq!(std::mem::offset_of!(VaConfigAttrib, tipo), 0);
    }

    #[test]
    fn abre_no_drm_pede_leitura_e_escrita() {
        // O nó DRM precisa abrir em O_RDWR: a sonda C de referência
        // (`.sdd-out/va-probe-ref.c`) abre assim e o `vaCreateContext`
        // dela passa; com O_RDONLY (o `File::open`) o contexto falha
        // com ALLOCATION_FAILED (status VA 2) no iHD real.
        let dir = tempfile::tempdir().expect("tempdir do teste");
        let caminho = dir.path().join("renderDx");
        std::fs::write(&caminho, b"nodo falso").expect("escreve o nodo falso");
        let arquivo = VaapiDecoder::abre_no_drm(caminho.to_str().unwrap()).expect("abre o nodo");
        let flags = flags_do_fd(&arquivo).expect("lê as flags do fd");
        const O_ACCMODE: u32 = 0o3;
        const O_RDWR: u32 = 0o2;
        assert_eq!(
            flags & O_ACCMODE,
            O_RDWR,
            "o fd do DRM abre em O_RDWR (flags {flags:#o})"
        );
    }

    /// As flags de abertura do fd (`fcntl(F_GETFL)` via `/proc`, sem
    /// depender da libc): só o modo de acesso interessa ao teste.
    #[cfg(target_os = "linux")]
    fn flags_do_fd(arquivo: &std::fs::File) -> Option<u32> {
        use std::os::unix::io::AsRawFd;
        let fdinfo =
            std::fs::read_to_string(format!("/proc/self/fdinfo/{}", arquivo.as_raw_fd())).ok()?;
        fdinfo
            .lines()
            .find_map(|linha| linha.strip_prefix("flags:"))
            .and_then(|flags| flags.trim().parse::<u32>().ok())
    }

    #[test]
    fn prefere_no_da_gpu_que_desenha() {
        // Dois nós falsos: o Intel primeiro (a ordem antiga), o NVIDIA
        // depois (a GPU que desenha, `ZED_DEVICE_ID=0x2820`).
        let nos = vec![
            NoDrm {
                caminho: "/dev/dri/renderD128".to_string(),
                dispositivo: Some(0xa7a0),
            },
            NoDrm {
                caminho: "/dev/dri/renderD129".to_string(),
                dispositivo: Some(0x2820),
            },
        ];
        // O nó da GPU que desenha passa à frente.
        assert_eq!(
            ordena_nos(&nos, Some(0x2820)),
            vec![
                "/dev/dri/renderD129".to_string(),
                "/dev/dri/renderD128".to_string(),
            ]
        );
        // Sem a variável, a ordem não muda (o comportamento de antes).
        assert_eq!(
            ordena_nos(&nos, None),
            vec![
                "/dev/dri/renderD128".to_string(),
                "/dev/dri/renderD129".to_string(),
            ]
        );
        // Id que não bate em nenhum nó (sem VA-API na GPU que desenha):
        // usa o primeiro que presta.
        assert_eq!(
            ordena_nos(&nos, Some(0x9999)),
            vec![
                "/dev/dri/renderD128".to_string(),
                "/dev/dri/renderD129".to_string(),
            ]
        );
    }

    #[test]
    fn interpreta_id_pci_aceita_hex_do_sysfs_e_do_zed() {
        // O sysfs termina com `\n`; o usuário pode omitir o `0x`.
        assert_eq!(interpreta_id_pci("0x2820\n"), Some(0x2820));
        assert_eq!(interpreta_id_pci("0X2820"), Some(0x2820));
        assert_eq!(interpreta_id_pci("2820"), Some(0x2820));
        assert_eq!(interpreta_id_pci(""), None);
        assert_eq!(interpreta_id_pci("lixo"), None);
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
    fn load_best_forca_software_com_kill_switch() {
        // Com o kill switch, o hardware nem é tentado: ou sai o
        // programa, ou nada — e nada quebra.
        let _guarda = GuardaVaapi::fixa("0");
        match AnyDecoder::load_best() {
            None => eprintln!("SKIP load_best kill switch: sem OpenH264"),
            Some(decodificador) => assert!(
                !decodificador.is_hardware(),
                "TALUNE_VAAPI=0 força o programa"
            ),
        }
    }

    /// A mesma access unit IDR real do teste do programa (`h264_idr.264`,
    /// 64×64; ver `tests/fixtures/NOTICE.md`): pelo `AnyDecoder` forçado
    /// no programa, decodifica igual — dimensões e RGB íntegro. Sem
    /// biblioteca, pula (não falha).
    #[test]
    fn any_decoder_software_decodifica_o_mesmo_fixture_de_antes() {
        let caminho = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/h264_idr.264");
        let bytes = std::fs::read(&caminho).expect("lê a fixture h264_idr.264");
        let _guarda = GuardaVaapi::fixa("0");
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

    /// O SPS, o PPS, a primeira fatia (IDR) e os bytes brutos do NAL
    /// IDR da fixture main.
    fn parametros_da_main() -> (Sps, Pps, Fatia, u8, Vec<u8>) {
        let caminho = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/h264/main-bf2-640.h264");
        let bytes = std::fs::read(&caminho).expect("lê a fixture");
        let nals = divide_nals(&bytes);
        let rbsp = |tipo: u8| {
            let nal = nals.iter().find(|nal| nal.tipo == tipo).unwrap();
            tira_emulation_prevention(&nal.bytes[1..])
        };
        let sps = parse_sps(&rbsp(NAL_SPS)).unwrap();
        let pps = parse_pps(&rbsp(NAL_PPS), &sps).unwrap();
        let idr = nals.iter().find(|nal| nal.tipo == NAL_IDR).unwrap();
        let fatia = parse_fatia(
            &tira_emulation_prevention(&idr.bytes[1..]),
            &sps,
            &pps,
            idr.ref_idc,
            true,
        )
        .unwrap();
        let bruto = idr.bytes.to_vec();
        (sps, pps, fatia, idr.ref_idc, bruto)
    }

    #[test]
    fn primeira_au_traz_parametros_e_fatia_juntos() {
        // A AU 0 da main carrega SPS+PPS+IDR no mesmo buffer: o parse
        // guarda os parâmetros e a fatia é aceita na mesma chamada (nada
        // é rejeitado por "vir junto").
        let caminho = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/h264/main-bf2-640.h264");
        let bytes = std::fs::read(&caminho).expect("lê a fixture");
        let aus = divide_em_aus(&bytes);
        let nals = divide_nals(aus[0]);
        let tipos: Vec<u8> = nals.iter().map(|n| n.tipo).collect();
        // SEI (6) no meio é ignorado pelo decode (só SPS/PPS/fatia valem).
        assert_eq!(tipos, [NAL_SPS, NAL_PPS, 6, NAL_IDR]);
        let sps = parse_sps(&tira_emulation_prevention(&nals[0].bytes[1..])).unwrap();
        let pps = parse_pps(&tira_emulation_prevention(&nals[1].bytes[1..]), &sps).unwrap();
        assert_eq!(pps.sps_id, sps.id);
        let idr = &nals[3];
        let fatia = parse_fatia(
            &tira_emulation_prevention(&idr.bytes[1..]),
            &sps,
            &pps,
            idr.ref_idc,
            true,
        )
        .unwrap();
        assert_eq!(fatia.pps_id, pps.id);
        assert_eq!(fatia.primeiro_mb, 0);
    }

    #[test]
    fn decode_da_au0_chega_ate_a_sessao() {
        // Com o decodificador falso (sem perfis VA), a AU 0 real passa
        // pelo parse inteiro e só para na escolha do perfil — prova que
        // SPS+PPS+IDR juntos não são rejeitados antes da GPU.
        let mut falso = match decodificador_falso() {
            Some(falso) => falso,
            None => {
                eprintln!("SKIP decode_da_au0: sem libc");
                return;
            }
        };
        let caminho = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/h264/main-bf2-640.h264");
        let bytes = std::fs::read(&caminho).expect("lê a fixture");
        let aus = divide_em_aus(&bytes);
        let erro = falso.decode(aus[0]).unwrap_err();
        assert_eq!(erro, H264Error::Unsupported);
        let motivo = falso
            .ultimo_motivo
            .clone()
            .expect("falha registra o motivo");
        assert_eq!(motivo.etapa, "perfil_va");
    }

    #[test]
    fn tamanho_codificado_e_o_alinhado_em_mb() {
        // Surfaces e contexto usam o tamanho codificado (MBs × 16), não
        // o visível com crop — nas 3 fixtures dá 640×640.
        for nome in [
            "main-bf2-640.h264",
            "baseline-640.h264",
            "high-bf3-640.h264",
        ] {
            let caminho = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/h264")
                .join(nome);
            let bytes = std::fs::read(&caminho).expect("lê a fixture");
            let nals = divide_nals(&bytes);
            let sps_nal = nals.iter().find(|n| n.tipo == NAL_SPS).unwrap();
            let sps = parse_sps(&tira_emulation_prevention(&sps_nal.bytes[1..])).unwrap();
            assert_eq!(tamanho_codificado(&sps), (640, 640), "{nome}");
            assert_eq!(
                tamanho_codificado(&sps),
                (sps.mb_largura * 16, sps.mb_altura * 16),
                "{nome}"
            );
        }
    }

    #[test]
    fn queda_para_programa_preservada() {
        // Hardware que falha vira programa sem erro visível: aqui o falso
        // falha no parse (sem GPU) e a troca acontece igual.
        if Decoder::load().is_none() {
            eprintln!("SKIP queda_para_programa: OpenH264 ausente");
            return;
        }
        let falso = match decodificador_falso() {
            Some(falso) => falso,
            None => {
                eprintln!("SKIP queda_para_programa: sem libc");
                return;
            }
        };
        let mut qualquer = AnyDecoder::Hardware(Box::new(falso));
        assert!(qualquer.is_hardware());
        let au = [0, 0, 0, 1, 0x41, 0xAA, 0xBB];
        let _ = qualquer.decode(&au);
        assert!(!qualquer.is_hardware(), "falhou: caiu para o programa");
    }

    #[test]
    fn escolhe_perfil_por_constraints() {
        // Main e High: exatos, sem queda nem subida.
        assert_eq!(
            escolhe_perfil(77, false, &[VA_PROFILE_H264_MAIN]),
            Ok(VA_PROFILE_H264_MAIN)
        );
        assert_eq!(
            escolhe_perfil(100, false, &[VA_PROFILE_H264_HIGH]),
            Ok(VA_PROFILE_H264_HIGH)
        );
        assert!(escolhe_perfil(100, false, &[VA_PROFILE_H264_MAIN]).is_err());
        assert!(escolhe_perfil(77, false, &[VA_PROFILE_H264_HIGH]).is_err());
        // Baseline contida (constraint_set1) prefere o perfil contido;
        // sem ele, o Main decodifica o subconjunto (FMO/ASO barrados).
        assert_eq!(
            escolhe_perfil(
                66,
                true,
                &[VA_PROFILE_H264_MAIN, VA_PROFILE_H264_CONSTRAINED_BASELINE]
            ),
            Ok(VA_PROFILE_H264_CONSTRAINED_BASELINE)
        );
        assert_eq!(
            escolhe_perfil(66, true, &[VA_PROFILE_H264_MAIN]),
            Ok(VA_PROFILE_H264_MAIN)
        );
        // Baseline plena prefere o Main; sem ele, o contido serve.
        assert_eq!(
            escolhe_perfil(
                66,
                false,
                &[VA_PROFILE_H264_MAIN, VA_PROFILE_H264_CONSTRAINED_BASELINE]
            ),
            Ok(VA_PROFILE_H264_MAIN)
        );
        assert_eq!(
            escolhe_perfil(66, false, &[VA_PROFILE_H264_CONSTRAINED_BASELINE]),
            Ok(VA_PROFILE_H264_CONSTRAINED_BASELINE)
        );
        // Sem perfil algum, ou perfil estranho, não há hardware.
        assert!(escolhe_perfil(66, true, &[]).is_err());
        assert!(escolhe_perfil(88, false, &[VA_PROFILE_H264_MAIN]).is_err());
    }

    #[test]
    fn deslocamento_bruto_conta_prevencao() {
        // Cabeçalho do NAL + `00 00 03 AA`: o `03` é prevenção de
        // emulação (no RBSP valem `00 00 AA`).
        let nal = [0x65u8, 0x00, 0x00, 0x03, 0xAA, 0xBB];
        // Cabeçalho de 16 bits no RBSP (`00 00`): no bruto, 8 (NAL) +
        // 16 + 8 (o `03`, que antecede o primeiro bit de slice_data()).
        assert_eq!(deslocamento_bruto_bits(&nal, 16), 32);
        // Cabeçalho de 8 bits: 8 + 8, sem prevenção no caminho.
        assert_eq!(deslocamento_bruto_bits(&nal, 8), 16);
        // Cabeçalho no meio do terceiro byte do RBSP (20 bits): 8 + 16
        // + 8 (o `03`) + 4.
        assert_eq!(deslocamento_bruto_bits(&nal, 20), 36);
        // Sem prevenção, vale o `8 + bits` de antes.
        let limpo = [0x65u8, 0x11, 0x22, 0x33];
        assert_eq!(deslocamento_bruto_bits(&limpo, 20), 28);
    }

    #[test]
    fn seq_bits_posicoes_do_va_h() {
        // Ordem do `va.h` (`seq_fields.bits`, libva 2.24): chroma 0-1,
        // residual 2, gaps 3, frame_mbs_only 4, mb_adaptive 5, direct_8x8
        // 6, MinLuma 7, log2_frame 8-11, poc_tipo 12-13, log2_poc 14-17,
        // delta_zero 18 (sem bit reservado no meio).
        let (sps, _, _, _, _) = parametros_da_main();
        let v = seq_bits(&sps);
        assert_eq!(v & 0x7, 1, "chroma 4:2:0 nos bits 0-1, residual 0");
        assert_eq!((v >> 3) & 1, u32::from(sps.gaps_ok), "gaps no bit 3");
        assert_eq!((v >> 4) & 1, 1, "frame_mbs_only no bit 4");
        assert_eq!((v >> 5) & 1, 0, "mb_adaptive zerado no bit 5");
        assert_eq!(
            (v >> 6) & 1,
            u32::from(sps.direct_8x8),
            "direct_8x8 no bit 6"
        );
        assert_eq!((v >> 7) & 1, u32::from(sps.nivel >= 31), "MinLuma no bit 7");
        assert_eq!(
            (v >> 8) & 0xF,
            sps.log2_max_frame_num - 4,
            "log2_frame 8-11"
        );
        assert_eq!((v >> 12) & 0x3, u32::from(sps.poc_tipo), "poc_tipo 12-13");
        if sps.poc_tipo == 0 {
            assert_eq!((v >> 14) & 0xF, sps.log2_max_poc_lsb - 4, "log2_poc 14-17");
        }
        if sps.poc_tipo == 1 {
            assert_eq!(
                (v >> 18) & 1,
                u32::from(sps.delta_poc_zero),
                "delta_zero 18"
            );
        }
    }

    #[test]
    fn pic_param_bits_da_fixture() {
        // Os parâmetros da VA do IDR da main, sem GPU: cada bit dos
        // campos vem dos valores já fixados do SPS/PPS (perfil 77,
        // 40x40 MBs, POC tipo 0, CABAC, qp 8/-2).
        let (sps, pps, fatia, ref_idc, bruto) = parametros_da_main();
        let param = monta_pic_param(&sps, &pps, &fatia, ref_idc, 0, 42, &[]);
        assert_eq!((param.pic_w_mbs_minus1, param.pic_h_mbs_minus1), (39, 39));
        assert_eq!(param.num_ref_frames, 4);
        assert_eq!(param.frame_num, 0);
        assert_eq!(param.seq_fields, 32977);
        assert_eq!(param.pic_fields, 1291);
        assert_eq!(param.pic_init_qp_minus26, 8);
        assert_eq!(param.pic_init_qs_minus26, 0);
        assert_eq!(param.chroma_qp_index_offset, -2);
        assert_eq!(param.second_chroma_qp_index_offset, -2);
        assert_eq!(param.curr_pic.picture_id, 42);
        assert_eq!(param.curr_pic.frame_idx, 0);
        assert_eq!(param.curr_pic.flags, VA_PIC_SHORT_TERM);
        assert_eq!((param.curr_pic.top_poc, param.curr_pic.bottom_poc), (0, 0));
        // DPB vazia no IDR: tudo inválido.
        for slot in &param.refs {
            assert_eq!(slot.picture_id, VA_INVALID_ID);
            assert_eq!(slot.flags, VA_PIC_INVALID);
        }
        // Fatia IDR: NAL inteiro no buffer, tipo I, sem refs ativas.
        let fatia_param = monta_slice_param(&fatia, &[], &[], &bruto).unwrap();
        assert_eq!(fatia_param.slice_data_size, 4812);
        assert_eq!(fatia_param.slice_data_size as usize, bruto.len());
        assert_eq!(fatia_param.slice_data_offset, 0);
        assert_eq!(fatia_param.slice_data_flag, VA_SLICE_DATA_FLAG_ALL);
        assert_eq!(fatia_param.slice_type, 2);
        assert_eq!(fatia_param.first_mb_in_slice, 0);
        // O trace do ffmpeg na mesma imagem e GPU (`ff.trace.*.thd-0x000fb769`):
        // fatia I não carrega `cabac_init_idc` (7.3.3), então o qp_delta é 1
        // e o `slice_data()` começa no bit 36 (1 a menos que o parse errado).
        assert_eq!(fatia.cabac_init_idc, 0);
        assert_eq!(fatia.qp_delta, 1);
        assert_eq!(fatia_param.slice_data_bit_offset, 36);
        // O deslocamento bruto nunca é menor que o do RBSP (a prevenção
        // só soma bits).
        assert!(u32::from(fatia_param.slice_data_bit_offset) >= 8 + fatia.bits_cabecalho as u32);
        for slot in fatia_param
            .ref_pic_list0
            .iter()
            .chain(fatia_param.ref_pic_list1.iter())
        {
            assert_eq!(slot.picture_id, VA_INVALID_ID);
        }
        // Sem matrizes no fluxo: plana em 16.
        let iq = monta_iq(&sps, &pps);
        assert!(iq.scaling_4x4.iter().all(|l| l.iter().all(|v| *v == 16)));
        assert!(iq.scaling_8x8.iter().all(|l| l.iter().all(|v| *v == 16)));
    }

    #[test]
    fn fatia_i_envia_zero_refs_ativas() {
        // Fatia I não usa refs: o ffmpeg envia `num_ref_idx_l0/l1_active_
        // minus1 = 0` (não o padrão do PPS menos 1 — a high au00, com
        // padrão 4, ia com 3).
        let caminho = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/h264/high-bf3-640.h264");
        let bytes = std::fs::read(&caminho).expect("lê a fixture");
        let nals = divide_nals(&bytes);
        let rbsp = |tipo: u8| {
            let nal = nals.iter().find(|nal| nal.tipo == tipo).unwrap();
            tira_emulation_prevention(&nal.bytes[1..])
        };
        let sps = parse_sps(&rbsp(NAL_SPS)).unwrap();
        let pps = parse_pps(&rbsp(NAL_PPS), &sps).unwrap();
        let fatias: Vec<_> = nals
            .iter()
            .filter(|nal| (1..=5).contains(&nal.tipo))
            .collect();
        let nal_i = fatias[0];
        let fatia = parse_fatia(
            &tira_emulation_prevention(&nal_i.bytes[1..]),
            &sps,
            &pps,
            nal_i.ref_idc,
            true,
        )
        .unwrap();
        assert_eq!((fatia.tipo, fatia.num_ref_l0), (2, 4));
        let param = monta_slice_param(&fatia, &[], &[], nal_i.bytes).unwrap();
        assert_eq!(param.num_ref_l0, 0);
        assert_eq!(param.num_ref_l1, 0);
        // Guarda: P com 3 ativos segue enviando `3 - 1` (high au03).
        let nal_p = fatias[3];
        let fatia_p = parse_fatia(
            &tira_emulation_prevention(&nal_p.bytes[1..]),
            &sps,
            &pps,
            nal_p.ref_idc,
            false,
        )
        .unwrap();
        assert_eq!((fatia_p.tipo, fatia_p.num_ref_l0), (0, 3));
        let param_p = monta_slice_param(&fatia_p, &[], &[], nal_p.bytes).unwrap();
        assert_eq!(param_p.num_ref_l0, 2);
    }

    #[test]
    fn pps_high_transform_8x8() {
        // A fixture High carrega `transform_8x8_mode_flag` na cauda do
        // PPS (só existe com `more_rbsp_data()`): sem o bit 4 do
        // `pic_fields` o iHD recusa a primeira imagem (ver F9).
        let caminho = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/h264/high-bf3-640.h264");
        let bytes = std::fs::read(&caminho).expect("lê a fixture");
        let nals = divide_nals(&bytes);
        let rbsp = |tipo: u8| {
            let nal = nals.iter().find(|nal| nal.tipo == tipo).unwrap();
            tira_emulation_prevention(&nal.bytes[1..])
        };
        let sps = parse_sps(&rbsp(NAL_SPS)).unwrap();
        assert_eq!(sps.perfil, 100);
        let pps = parse_pps(&rbsp(NAL_PPS), &sps).unwrap();
        assert!(pps.transform_8x8, "a cauda do PPS High liga o flag");
        let idr = nals.iter().find(|nal| nal.tipo == NAL_IDR).unwrap();
        // O campo passa pela mesma função que o decodificador usa.
        assert_eq!(pic_bits(&pps, idr.ref_idc), 0x51b);
        // A Main não tem a cauda: bit 4 apagado, `0x50b`.
        let (_, pps_main, _, ref_idc_main, _) = parametros_da_main();
        assert!(!pps_main.transform_8x8);
        assert_eq!(pic_bits(&pps_main, ref_idc_main), 0x50b);
    }

    #[test]
    fn curr_pic_marca_short_term_mesmo_sem_ref() {
        // O ffmpeg marca `CurrPic.flags = SHORT_TERM` nas 22 imagens do
        // trace, inclusive nas B sem referência (que levam `0x10b` no
        // `pic_fields`, sem o `reference_pic_flag`): iguala ele.
        let caminho = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/h264/main-bf2-640.h264");
        let bytes = std::fs::read(&caminho).expect("lê a fixture");
        let aus = divide_em_aus(&bytes);
        let nals = divide_nals(&bytes);
        // A AU 2 é a B sem referência (`ref_idc = 0`, `frame_num = 2`).
        let au2 = divide_nals(aus[2]);
        let b = au2.iter().find(|n| n.tipo == 1).unwrap();
        assert_eq!(b.ref_idc, 0);
        let sps_nal = nals.iter().find(|n| n.tipo == NAL_SPS).unwrap();
        let sps = parse_sps(&tira_emulation_prevention(&sps_nal.bytes[1..])).unwrap();
        let pps_nal = nals.iter().find(|n| n.tipo == NAL_PPS).unwrap();
        let pps = parse_pps(&tira_emulation_prevention(&pps_nal.bytes[1..]), &sps).unwrap();
        let fatia = parse_fatia(
            &tira_emulation_prevention(&b.bytes[1..]),
            &sps,
            &pps,
            b.ref_idc,
            false,
        )
        .unwrap();
        let param = monta_pic_param(&sps, &pps, &fatia, b.ref_idc, 2, 42, &[]);
        assert_eq!(param.curr_pic.flags, VA_PIC_SHORT_TERM);
        assert_eq!(param.pic_fields & (1 << 10), 0);
    }

    #[test]
    fn cada_au_tem_uma_fatia_nas_fixtures() {
        // As 3 fixtures trazem 1 NAL de fatia por AU (45 AUs cada): o
        // envio monta 1 `VASliceParameterBufferH264` por NAL de fatia, e
        // aqui vale 1 parâmetro + 1 dados por imagem (ver F8.5).
        for nome in [
            "main-bf2-640.h264",
            "baseline-640.h264",
            "high-bf3-640.h264",
        ] {
            let caminho = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/h264")
                .join(nome);
            let bytes = std::fs::read(&caminho).expect("lê a fixture");
            let aus = divide_em_aus(&bytes);
            assert_eq!(aus.len(), 45, "{nome}");
            for (i, au) in aus.iter().enumerate() {
                let fatias = divide_nals(au)
                    .iter()
                    .filter(|n| (1..=5).contains(&n.tipo))
                    .count();
                assert_eq!(fatias, 1, "{nome} au{i}");
            }
        }
    }

    /// Divide o Annex B em AUs (uma por fatia, com os parâmetros grudados
    /// — como o app entrega ao `decode`).
    fn divide_em_aus(bytes: &[u8]) -> Vec<&[u8]> {
        let nals = divide_nals(bytes);
        let mut aus = Vec::new();
        let mut inicio = None;
        for nal in &nals {
            if inicio.is_none() {
                inicio = Some(nal.alcance.start);
            }
            if (1..=5).contains(&nal.tipo) {
                aus.push(&bytes[inicio.unwrap_or(nal.alcance.start)..nal.alcance.end]);
                inicio = None;
            }
        }
        aus
    }

    /// Decodifica todas as AUs no programa + dreno (cap no dreno).
    fn decodifica_programa(decodificador: &mut Decoder, aus: &[&[u8]]) -> Vec<Frame> {
        let mut quadros = Vec::new();
        for au in aus {
            if let Some(quadro) = decodificador.decode(au).expect("programa decodifica a AU") {
                quadros.push(quadro);
            }
        }
        for _ in 0..64 {
            match decodificador.flush().expect("programa drena") {
                Some(quadro) => quadros.push(quadro),
                None => break,
            }
        }
        quadros
    }

    /// Decodifica todas as AUs no hardware + dreno (cap no dreno). No
    /// pânico vai o motivo interno (etapa + status VA), não só o
    /// `Unsupported` público.
    fn decodifica_hardware(decodificador: &mut VaapiDecoder, aus: &[&[u8]]) -> Vec<Frame> {
        let mut quadros = Vec::new();
        for au in aus {
            let pronto = decodificador.decode(au).unwrap_or_else(|erro| {
                panic!(
                    "hardware decodifica a AU: {erro:?} [{}]",
                    decodificador.motivo_texto()
                )
            });
            if let Some(quadro) = pronto {
                quadros.push(quadro);
            }
        }
        for _ in 0..64 {
            match decodificador.flush().expect("hardware drena") {
                Some(quadro) => quadros.push(quadro),
                None => break,
            }
        }
        quadros
    }

    /// Diferença absoluta média por byte entre o quadro do programa (RGB)
    /// e o do hardware (BGR): compara canal a canal.
    fn diferenca_media(programa: &Frame, hardware: &Frame) -> f64 {
        assert_eq!(programa.rgb.len(), hardware.rgb.len());
        let (trios_sw, _) = programa.rgb.as_chunks::<3>();
        let (trios_va, _) = hardware.rgb.as_chunks::<3>();
        let soma: u64 = trios_sw
            .iter()
            .zip(trios_va.iter())
            .map(|(p, h)| {
                (p[0] as i16 - h[0] as i16).unsigned_abs() as u64
                    + (p[1] as i16 - h[1] as i16).unsigned_abs() as u64
                    + (p[2] as i16 - h[2] as i16).unsigned_abs() as u64
            })
            .sum();
        soma as f64 / programa.rgb.len() as f64
    }

    /// A VA-API decodifica igual ao programa nas 3 fixtures (contagem,
    /// dimensões e pixels a menos de 4.0 de média por byte). Sem dispo-
    /// sitivo VA (areia, CI sem GPU), pula com SKIP — a metade do
    /// programa roda em todo lugar e fixa a contagem esperada.
    ///
    /// O programa sai com menos quadros que o hardware nas fixtures com
    /// B-frames (43/45 na main, 42/45 na high; 45/45 na baseline): o
    /// `Decoder::flush` alimenta entrada vazia em vez do `FlushFrame`,
    /// então os Bs finais presos no buffer de reordenação nunca saem
    /// (pré-existente; no app o IDR da volta drena tudo e nada se perde).
    /// A saída do programa é o prefixo exato da ordem de apresentação
    /// (provado quadro a quadro contra o ffmpeg, MAD ~0.63 só do
    /// arredondamento YUV→RGB): a comparação usa esse prefixo, e o
    /// hardware tem que sair os 45 sozinho.
    #[test]
    fn vaapi_equivale_ao_software() {
        let _guarda = GuardaVaapi::trava();
        if std::env::var("TALUNE_VAAPI").as_deref() == Ok("0") {
            eprintln!("SKIP vaapi_equivale_ao_software: kill switch TALUNE_VAAPI=0");
            return;
        }
        if Decoder::load().is_none() {
            eprintln!("SKIP vaapi_equivale_ao_software: OpenH264 ausente");
            return;
        }
        for (nome, saidas_sw) in [
            ("main-bf2-640.h264", 43),
            ("baseline-640.h264", 45),
            ("high-bf3-640.h264", 42),
        ] {
            let caminho = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/h264")
                .join(nome);
            let bytes = std::fs::read(&caminho).expect("lê a fixture");
            let aus = divide_em_aus(&bytes);
            assert_eq!(aus.len(), 45, "{nome}: uma AU por quadro");
            let mut programa = Decoder::load().expect("OpenH264 presente");
            let quadros_sw = decodifica_programa(&mut programa, &aus);
            assert_eq!(
                quadros_sw.len(),
                saidas_sw,
                "{nome}: o programa sai {saidas_sw}"
            );
            let mut hardware = match VaapiDecoder::load() {
                Some(decodificador) => decodificador,
                None => {
                    eprintln!("SKIP {nome}: sem VA-API (libva, /dev/dri ou perfil H264)");
                    continue;
                }
            };
            let quadros_va = decodifica_hardware(&mut hardware, &aus);
            assert_eq!(quadros_va.len(), 45, "{nome}: o hardware sai 45");
            for (i, (sw, va)) in quadros_sw.iter().zip(quadros_va.iter()).enumerate() {
                assert_eq!((sw.width, sw.height), (640, 640), "{nome} quadro {i}");
                assert_eq!((va.width, va.height), (640, 640), "{nome} quadro {i}");
                let mad = diferenca_media(sw, va);
                assert!(mad < 4.0, "{nome} quadro {i}: MAD {mad} acima de 4.0");
            }
        }
    }
}
