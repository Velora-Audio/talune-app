//! Sintaxe H.264 pura (sem GPU): Exp-Golomb, SPS/PPS/cabeçalho de fatia.
//!
//! Tudo aqui é função pura sobre bytes, testada sem hardware: o
//! decodificador VA-API (`super`) usa o resultado para preencher os
//! parâmetros da libva. Erro de sintaxe truncada vira [`H264Error::Invalid`];
//! construção válida mas fora do suportado (entrelaçado, 4:2:2/4:4:4,
//! FMO, SP/SI, refs longas) vira [`H264Error::Unsupported`] — e quem
//! chama cai para a OpenH264.

use std::ops::Range;

use crate::h264::H264Error;

/// Leitor de bits MSB-primeiro sobre o RBSP (sem prevenção de emulação).
pub struct LeitorBits<'a> {
    dados: &'a [u8],
    pos: usize,
}

impl<'a> LeitorBits<'a> {
    /// Começa no primeiro bit de `dados`.
    pub fn novo(dados: &'a [u8]) -> Self {
        Self { dados, pos: 0 }
    }

    /// Bits consumidos até aqui (p/ `slice_data_bit_offset` da VA).
    pub fn posicao(&self) -> usize {
        self.pos
    }

    /// Bits ainda não lidos.
    pub fn restantes(&self) -> usize {
        self.dados.len() * 8 - self.pos
    }

    /// Lê `n` bits (1–32) como inteiro sem sinal.
    pub fn ler_bits(&mut self, n: u32) -> Result<u32, H264Error> {
        if n == 0 || n > 32 || self.restantes() < n as usize {
            return Err(H264Error::Invalid("bits além do fim do NAL"));
        }
        let mut valor = 0u32;
        for _ in 0..n {
            let byte = self.dados[self.pos / 8];
            let bit = (byte >> (7 - (self.pos % 8))) & 1;
            valor = (valor << 1) | u32::from(bit);
            self.pos += 1;
        }
        Ok(valor)
    }

    /// Lê um flag de 1 bit.
    fn ler_flag(&mut self) -> Result<bool, H264Error> {
        Ok(self.ler_bits(1)? == 1)
    }

    /// Lê um código Exp-Golomb sem sinal (`ue(v)`).
    pub fn ler_ue(&mut self) -> Result<u32, H264Error> {
        let mut zeros = 0u32;
        while self.ler_bits(1)? == 0 {
            zeros += 1;
            if zeros > 31 {
                return Err(H264Error::Invalid("Exp-Golomb longo demais"));
            }
        }
        if zeros == 0 {
            return Ok(0);
        }
        let resto = self.ler_bits(zeros)?;
        Ok((1u32 << zeros) - 1 + resto)
    }

    /// Lê um código Exp-Golomb com sinal (`se(v)`).
    pub fn ler_se(&mut self) -> Result<i32, H264Error> {
        let codigo = u64::from(self.ler_ue()?);
        let valor = if codigo % 2 == 1 {
            codigo.div_ceil(2) as i64
        } else {
            -((codigo / 2) as i64)
        };
        i32::try_from(valor).map_err(|_| H264Error::Invalid("se(v) fora do i32"))
    }

    /// Se há dados além do `rbsp_trailing_bits` (o bit de parada mais o
    /// enchimento até o fim do byte): quando o resto cabe no byte atual,
    /// confere o padrão (`1` seguido de zeros) em vez do tamanho, porque
    /// a cauda do PPS High preenche o byte exato sem sobra (ver F9).
    fn tem_mais_rbsp(&self) -> bool {
        let restantes = self.restantes();
        if restantes == 0 {
            return false;
        }
        let ate_fim_do_byte = 8 - (self.pos % 8);
        if restantes > ate_fim_do_byte {
            return true;
        }
        let bit = |i: usize| {
            let byte = self.dados[(self.pos + i) / 8];
            (byte >> (7 - ((self.pos + i) % 8))) & 1
        };
        // Só é parada+enchimento se for `1` seguido só de zeros.
        bit(0) == 0 || (1..restantes).any(|i| bit(i) == 1)
    }
}

/// Tira os bytes de prevenção de emulação (`00 00 03` → `00 00`).
pub fn tira_emulation_prevention(nal: &[u8]) -> Vec<u8> {
    let mut fora = Vec::with_capacity(nal.len());
    let mut i = 0;
    while i < nal.len() {
        if i + 2 < nal.len() && nal[i] == 0 && nal[i + 1] == 0 && nal[i + 2] == 3 {
            fora.extend_from_slice(&[0, 0]);
            i += 3;
        } else {
            fora.push(nal[i]);
            i += 1;
        }
    }
    fora
}

/// Um NAL com tipo, `ref_idc` e o alcance em bytes no buffer original
/// (com o código de início — a VA recebe o NAL intacto).
pub struct NalCru<'a> {
    /// Os 5 bits baixos do cabeçalho (`1` fatia comum, `5` IDR…).
    pub tipo: u8,
    /// Os 2 bits de `nal_ref_idc` (0 = quadro não-referência).
    pub ref_idc: u8,
    /// O NAL completo (cabeçalho + carga), sem o código de início.
    pub bytes: &'a [u8],
    /// O NAL no buffer original, com o código de início (lido nos testes).
    #[allow(dead_code)]
    pub alcance: Range<usize>,
}

/// Fatia o fluxo Annex B em NALs (os dois códigos de início; lixo antes
/// do primeiro código é pulado, NALs vazios ignorados).
pub fn divide_nals(bytes: &[u8]) -> Vec<NalCru<'_>> {
    let mut marcas: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i + 3 <= bytes.len() {
        let codigo = if bytes[i] == 0 && bytes[i + 1] == 0 && bytes[i + 2] == 1 {
            Some(3)
        } else if i + 4 <= bytes.len()
            && bytes[i] == 0
            && bytes[i + 1] == 0
            && bytes[i + 2] == 0
            && bytes[i + 3] == 1
        {
            Some(4)
        } else {
            None
        };
        if let Some(tamanho) = codigo {
            marcas.push((i, tamanho));
            i += tamanho;
        } else {
            i += 1;
        }
    }
    let mut nals = Vec::new();
    for (posicao, marca) in marcas.iter().enumerate() {
        let comeco = marca.0 + marca.1;
        let fim = marcas
            .get(posicao + 1)
            .map(|proxima| proxima.0)
            .unwrap_or(bytes.len());
        if comeco >= fim {
            continue;
        }
        let corpo = &bytes[comeco..fim];
        nals.push(NalCru {
            tipo: corpo[0] & 0x1f,
            ref_idc: (corpo[0] >> 5) & 3,
            bytes: corpo,
            alcance: marca.0..fim,
        });
    }
    nals
}

/// Parâmetros da sequência (SPS) já validados: só progressivo 8 bits
/// 4:2:0 com uma fatia por grupo — o resto cai em `Unsupported`.
#[derive(Debug)]
pub struct Sps {
    /// `profile_idc` (66, 77 ou 100 aqui).
    pub perfil: u8,
    /// Byte de `constraint_set*` (p/ o perfil VA: `constraint_set1_flag`
    /// é o bit `0x40`).
    pub restricoes: u8,
    /// `level_idc`.
    pub nivel: u8,
    /// `seq_parameter_set_id`.
    pub id: u32,
    /// `log2_max_frame_num_minus4 + 4`.
    pub log2_max_frame_num: u32,
    /// `pic_order_cnt_type` (0, 1 ou 2).
    pub poc_tipo: u8,
    /// `log2_max_pic_order_cnt_lsb_minus4 + 4` (só tipo 0).
    pub log2_max_poc_lsb: u32,
    /// `delta_pic_order_always_zero_flag` (só tipo 1).
    pub delta_poc_zero: bool,
    /// `offset_for_non_ref_pic` (só tipo 1).
    pub offset_nao_ref: i32,
    /// `offset_for_top_to_bottom_field` (só tipo 1).
    pub offset_top_bottom: i32,
    /// `offset_for_ref_frame` (só tipo 1).
    pub offset_ciclos: Vec<i32>,
    /// `num_ref_frames`.
    pub num_ref_frames: u32,
    /// `gaps_in_frame_num_value_allowed_flag`.
    pub gaps_ok: bool,
    /// Largura em macroblocos (`pic_width_in_mbs_minus1 + 1`).
    pub mb_largura: u32,
    /// Altura em macroblocos (`pic_height_in_map_units_minus1 + 1`).
    pub mb_altura: u32,
    /// `direct_8x8_inference_flag`.
    pub direct_8x8: bool,
    /// Largura visível (crop aplicado).
    pub largura: u32,
    /// Altura visível (crop aplicado).
    pub altura: u32,
    /// Recorte `[esq, dir, topo, base]` em pixels (p/ a leitura da VA).
    pub crop: [u32; 4],
    /// `max_num_reorder_frames` do VUI, ou `num_ref_frames` sem VUI.
    pub max_reorder: u32,
    /// Listas 4x4 em ordem raster p/ a VA (planas sem matriz no fluxo).
    pub scaling_4x4: [[u8; 16]; 6],
    /// Listas 8x8 em ordem raster p/ a VA (planas sem matriz no fluxo).
    pub scaling_8x8: [[u8; 64]; 2],
    /// Se o fluxo trouxe matrizes de quantização.
    pub tem_scaling: bool,
}

/// Varredura em zigue-zague 4x4: o índice é a posição no fluxo, o
/// valor é a posição raster que a VA espera.
const ZIGZAG_4X4: [usize; 16] = [0, 1, 4, 8, 5, 2, 3, 6, 9, 12, 13, 10, 7, 11, 14, 15];

/// Varredura em zigue-zague 8x8 de quadro (só progressivo chega aqui):
/// o índice é a posição no fluxo, o valor é a posição raster da VA.
const ZIGZAG_8X8: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

/// Matrizes padrão da tabela 7-2 em ordem raster (como a VA espera).
const PADRAO_4X4_INTRA: [u8; 16] = [
    6, 13, 13, 20, 20, 20, 28, 28, 28, 28, 32, 32, 32, 37, 37, 42,
];
const PADRAO_4X4_INTER: [u8; 16] = [
    10, 14, 14, 16, 16, 16, 20, 20, 20, 20, 22, 22, 22, 24, 24, 27,
];
const PADRAO_8X8_INTRA: [u8; 64] = [
    6, 10, 10, 13, 11, 13, 16, 16, 16, 16, 18, 18, 21, 21, 21, 21, 18, 18, 22, 22, 22, 22, 24, 24,
    24, 24, 25, 25, 25, 25, 25, 25, 27, 27, 27, 27, 27, 27, 27, 27, 28, 28, 28, 28, 28, 28, 28, 29,
    29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29,
];
const PADRAO_8X8_INTER: [u8; 64] = [
    9, 13, 13, 15, 13, 15, 17, 17, 17, 17, 19, 19, 21, 21, 21, 21, 19, 19, 23, 23, 23, 23, 25, 25,
    25, 25, 27, 27, 27, 27, 27, 27, 29, 29, 29, 29, 29, 29, 29, 29, 31, 31, 31, 31, 31, 31, 31, 32,
    32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32,
];

/// Uma lista de quantização lida (7.3.2.1.1.1): os valores em ordem
/// raster (zigue-zague do fluxo convertido) e se o padrão 7-2 vale no
/// lugar (`useDefaultScalingMatrixFlag`, que quem chama aplica).
fn le_scaling_list<const N: usize>(
    leitor: &mut LeitorBits<'_>,
    zigzag: &[usize; N],
) -> Result<([u8; N], bool), H264Error> {
    let mut varredura = [0u8; N];
    let mut padrao = false;
    let mut ultimo = 8i32;
    let mut proximo = 8i32;
    for (posicao, slot) in varredura.iter_mut().enumerate() {
        if proximo != 0 {
            let delta = leitor.ler_se()?;
            proximo = (ultimo + delta).rem_euclid(256);
            if posicao == 0 && proximo == 0 {
                padrao = true;
            }
        }
        let valor = if proximo == 0 { ultimo } else { proximo };
        *slot = valor as u8;
        ultimo = valor;
    }
    let mut raster = [0u8; N];
    for (i, &destino) in zigzag.iter().enumerate() {
        raster[destino] = varredura[i];
    }
    Ok((raster, padrao))
}

/// Lê as matrizes do SPS/PPS para os destinos (7.3.2.1.1 / 7.3.2.2):
/// lista presente decodifica do fluxo (raster, padrão 7-2 no
/// `useDefaultScalingMatrixFlag`); lista ausente herda a `reserva` —
/// o padrão 7-2 no SPS (regra A da 7.4.2.1.1) ou a matriz da sequência
/// no PPS (regra B da 7.4.2.2).
fn le_scaling_matrizes(
    leitor: &mut LeitorBits<'_>,
    tem_8x8: bool,
    reserva_4x4: &[[u8; 16]; 6],
    reserva_8x8: &[[u8; 64]; 2],
    matriz_4x4: &mut [[u8; 16]; 6],
    matriz_8x8: &mut [[u8; 64]; 2],
) -> Result<(), H264Error> {
    for (i, slot) in matriz_4x4.iter_mut().enumerate() {
        if leitor.ler_flag()? {
            let (lista, padrao) = le_scaling_list::<16>(leitor, &ZIGZAG_4X4)?;
            *slot = if padrao {
                if i < 3 {
                    PADRAO_4X4_INTRA
                } else {
                    PADRAO_4X4_INTER
                }
            } else {
                lista
            };
        } else {
            *slot = reserva_4x4[i];
        }
    }
    if tem_8x8 {
        for (i, slot) in matriz_8x8.iter_mut().enumerate() {
            if leitor.ler_flag()? {
                let (lista, padrao) = le_scaling_list::<64>(leitor, &ZIGZAG_8X8)?;
                *slot = if padrao {
                    if i == 0 {
                        PADRAO_8X8_INTRA
                    } else {
                        PADRAO_8X8_INTER
                    }
                } else {
                    lista
                };
            } else {
                *slot = reserva_8x8[i];
            }
        }
    }
    Ok(())
}

/// Pula os parâmetros HRD (E.1.2) sem interpretar.
fn pula_hrd(leitor: &mut LeitorBits<'_>) -> Result<(), H264Error> {
    let cpbs = leitor.ler_ue()?;
    if cpbs > 31 {
        return Err(H264Error::Invalid("cpb_cnt_minus1 fora da faixa"));
    }
    leitor.ler_bits(8)?; // bit_rate_scale + cpb_size_scale
    for _ in 0..=cpbs {
        leitor.ler_ue()?; // bit_rate_value_minus1
        leitor.ler_ue()?; // cpb_size_value_minus1
        leitor.ler_bits(1)?; // cbr_flag
    }
    leitor.ler_bits(20)?; // os 4 comprimentos de 5 bits
    Ok(())
}

/// Lê o VUI (E.1.1) e devolve `max_num_reorder_frames` (`None` sem a
/// restrição — quem chama usa o padrão).
fn le_vui(leitor: &mut LeitorBits<'_>) -> Result<Option<u32>, H264Error> {
    if leitor.ler_flag()? {
        let idc = leitor.ler_bits(8)?;
        if idc == 255 {
            leitor.ler_bits(32)?; // sar_width + sar_height
        }
    }
    if leitor.ler_flag()? {
        leitor.ler_bits(1)?; // overscan_appropriate
    }
    if leitor.ler_flag()? {
        leitor.ler_bits(4)?; // video_format + full_range
        if leitor.ler_flag()? {
            leitor.ler_bits(24)?; // colour_primaries/transfer/matrix
        }
    }
    if leitor.ler_flag()? {
        leitor.ler_ue()?; // chroma_sample_loc_type_top
        leitor.ler_ue()?; // chroma_sample_loc_type_bottom
    }
    if leitor.ler_flag()? {
        leitor.ler_bits(32)?; // num_units_in_tick
        leitor.ler_bits(32)?; // time_scale
        leitor.ler_bits(1)?; // fixed_frame_rate
    }
    let mut hrd = false;
    if leitor.ler_flag()? {
        pula_hrd(leitor)?;
        hrd = true;
    }
    if leitor.ler_flag()? {
        pula_hrd(leitor)?;
        hrd = true;
    }
    if hrd {
        leitor.ler_bits(1)?; // low_delay_hrd
    }
    leitor.ler_bits(1)?; // pic_struct_present
    if !leitor.ler_flag()? {
        return Ok(None);
    }
    leitor.ler_bits(1)?; // motion_vectors_over_pic_boundaries
    leitor.ler_ue()?; // max_bytes_per_pic_denom
    leitor.ler_ue()?; // max_bits_per_mb_denom
    leitor.ler_ue()?; // log2_max_mv_length_horizontal
    leitor.ler_ue()?; // log2_max_mv_length_vertical
    let reorder = leitor.ler_ue()?;
    leitor.ler_ue()?; // max_dec_frame_buffering
    if reorder > 16 {
        return Err(H264Error::Invalid("max_num_reorder_frames fora da faixa"));
    }
    Ok(Some(reorder))
}

/// Lado maior aceito num quadro, em macroblocos (4096 px, como a OpenH264).
const MB_MAXIMO: u32 = 256;

/// Lê o SPS do RBSP da carga (cabeçalho do NAL fora).
pub fn parse_sps(rbsp: &[u8]) -> Result<Sps, H264Error> {
    let mut leitor = LeitorBits::novo(rbsp);
    let perfil = leitor.ler_bits(8)? as u8;
    let restricoes = leitor.ler_bits(8)? as u8;
    let nivel = leitor.ler_bits(8)? as u8;
    let id = leitor.ler_ue()?;
    let mut matriz_4x4 = [[16u8; 16]; 6];
    let mut matriz_8x8 = [[16u8; 64]; 2];
    let mut tem_scaling = false;
    if [100, 110, 122, 244, 44, 83, 86, 118, 128, 138, 139, 134].contains(&perfil) {
        if leitor.ler_ue()? != 1 {
            return Err(H264Error::Unsupported);
        }
        if leitor.ler_ue()? != 0 || leitor.ler_ue()? != 0 {
            return Err(H264Error::Unsupported);
        }
        leitor.ler_bits(1)?; // qpprime_y_zero_transform_bypass
        if leitor.ler_flag()? {
            // Sem lista no SPS vale o padrão 7-2 (regra A da 7.4.2.1.1).
            let reserva_4x4 = [
                PADRAO_4X4_INTRA,
                PADRAO_4X4_INTRA,
                PADRAO_4X4_INTRA,
                PADRAO_4X4_INTER,
                PADRAO_4X4_INTER,
                PADRAO_4X4_INTER,
            ];
            let reserva_8x8 = [PADRAO_8X8_INTRA, PADRAO_8X8_INTER];
            le_scaling_matrizes(
                &mut leitor,
                true,
                &reserva_4x4,
                &reserva_8x8,
                &mut matriz_4x4,
                &mut matriz_8x8,
            )?;
            tem_scaling = true;
        }
    }
    let log2_max_frame_num = leitor.ler_ue()?;
    if log2_max_frame_num > 12 {
        return Err(H264Error::Invalid("log2_max_frame_num fora da faixa"));
    }
    let log2_max_frame_num = log2_max_frame_num + 4;
    let poc_tipo = leitor.ler_ue()?;
    if poc_tipo > 2 {
        return Err(H264Error::Invalid("pic_order_cnt_type fora da faixa"));
    }
    let poc_tipo = poc_tipo as u8;
    let mut log2_max_poc_lsb = 0;
    let mut delta_poc_zero = false;
    let mut offset_nao_ref = 0;
    let mut offset_top_bottom = 0;
    let mut offset_ciclos = Vec::new();
    if poc_tipo == 0 {
        let valor = leitor.ler_ue()?;
        if valor > 12 {
            return Err(H264Error::Invalid("log2_max_poc_lsb fora da faixa"));
        }
        log2_max_poc_lsb = valor + 4;
    } else if poc_tipo == 1 {
        delta_poc_zero = leitor.ler_flag()?;
        offset_nao_ref = leitor.ler_se()?;
        offset_top_bottom = leitor.ler_se()?;
        let ciclos = leitor.ler_ue()?;
        if ciclos > 255 {
            return Err(H264Error::Invalid("ciclos de POC fora da faixa"));
        }
        for _ in 0..ciclos {
            offset_ciclos.push(leitor.ler_se()?);
        }
    }
    let num_ref_frames = leitor.ler_ue()?;
    if num_ref_frames > 16 {
        return Err(H264Error::Unsupported);
    }
    let gaps_ok = leitor.ler_flag()?;
    let mb_largura = leitor.ler_ue()? + 1;
    let mb_altura = leitor.ler_ue()? + 1;
    if mb_largura > MB_MAXIMO || mb_altura > MB_MAXIMO {
        return Err(H264Error::Unsupported);
    }
    if !leitor.ler_flag()? {
        return Err(H264Error::Unsupported);
    }
    let direct_8x8 = leitor.ler_flag()?;
    let mut crop = [0u32; 4];
    if leitor.ler_flag()? {
        for lado in &mut crop {
            *lado = leitor.ler_ue()?;
        }
    }
    // CropUnitX = 2, CropUnitY = 2 (4:2:0 progressivo).
    let corta_x = crop[0]
        .checked_add(crop[1])
        .ok_or(H264Error::Invalid("crop inválido"))?;
    let corta_y = crop[2]
        .checked_add(crop[3])
        .ok_or(H264Error::Invalid("crop inválido"))?;
    let largura = mb_largura
        .checked_mul(16)
        .and_then(|total| total.checked_sub(corta_x.checked_mul(2)?))
        .ok_or(H264Error::Invalid("crop come a largura"))?;
    let altura = mb_altura
        .checked_mul(16)
        .and_then(|total| total.checked_sub(corta_y.checked_mul(2)?))
        .ok_or(H264Error::Invalid("crop come a altura"))?;
    if largura == 0 || altura == 0 {
        return Err(H264Error::Invalid("crop zera a imagem"));
    }
    let mut max_reorder = num_ref_frames;
    if leitor.ler_flag()? {
        // Com VUI mas sem a restrição, vale o padrão (`num_ref_frames`).
        max_reorder = le_vui(&mut leitor)?.unwrap_or(max_reorder);
    }
    Ok(Sps {
        perfil,
        restricoes,
        nivel,
        id,
        log2_max_frame_num,
        poc_tipo,
        log2_max_poc_lsb,
        delta_poc_zero,
        offset_nao_ref,
        offset_top_bottom,
        offset_ciclos,
        num_ref_frames,
        gaps_ok,
        mb_largura,
        mb_altura,
        direct_8x8,
        largura,
        altura,
        crop: [crop[0] * 2, crop[1] * 2, crop[2] * 2, crop[3] * 2],
        max_reorder,
        scaling_4x4: matriz_4x4,
        scaling_8x8: matriz_8x8,
        tem_scaling,
    })
}

/// Parâmetros da imagem (PPS).
#[derive(Debug)]
pub struct Pps {
    /// `pic_parameter_set_id`.
    pub id: u32,
    /// `seq_parameter_set_id`.
    pub sps_id: u32,
    /// `entropy_coding_mode_flag` (CABAC).
    pub cabac: bool,
    /// `bottom_field_pic_order_in_frame_present_flag`.
    pub ordem_pic_presente: bool,
    /// `num_ref_idx_l0_default_active_minus1 + 1`.
    pub num_ref_l0_padrao: u32,
    /// `num_ref_idx_l1_default_active_minus1 + 1`.
    pub num_ref_l1_padrao: u32,
    /// `weighted_pred_flag`.
    pub pred_ponderada: bool,
    /// `weighted_bipred_idc`.
    pub bipred_ponderado: u8,
    /// `pic_init_qp_minus26`.
    pub qp_init: i8,
    /// `pic_init_qs_minus26`.
    pub qs_init: i8,
    /// `chroma_qp_index_offset`.
    pub qp_croma: i8,
    /// `second_chroma_qp_index_offset`.
    pub qp_croma2: i8,
    /// `deblocking_filter_control_present_flag`.
    pub deblocking_presente: bool,
    /// `constrained_intra_pred_flag`.
    pub intra_restrita: bool,
    /// `redundant_pic_cnt_present_flag`.
    pub redundante_presente: bool,
    /// `transform_8x8_mode_flag`.
    pub transform_8x8: bool,
    /// Listas 4x4 do PPS (valem sobre as do SPS).
    pub scaling_4x4: [[u8; 16]; 6],
    /// Listas 8x8 do PPS (valem sobre as do SPS).
    pub scaling_8x8: [[u8; 64]; 2],
    /// Se o PPS trouxe matrizes próprias.
    pub tem_scaling: bool,
}

/// Lê o PPS do RBSP da carga (cabeçalho do NAL fora); as matrizes
/// partem das do SPS (a 7.4.2.2 manda herdar as ausentes no PPS).
pub fn parse_pps(rbsp: &[u8], sps: &Sps) -> Result<Pps, H264Error> {
    let mut leitor = LeitorBits::novo(rbsp);
    let id = leitor.ler_ue()?;
    let sps_id = leitor.ler_ue()?;
    let cabac = leitor.ler_flag()?;
    let ordem_pic_presente = leitor.ler_flag()?;
    if leitor.ler_ue()? != 0 {
        return Err(H264Error::Unsupported);
    }
    let num_ref_l0_padrao = leitor.ler_ue()?;
    let num_ref_l1_padrao = leitor.ler_ue()?;
    if num_ref_l0_padrao > 31 || num_ref_l1_padrao > 31 {
        return Err(H264Error::Invalid("refs padrão fora da faixa"));
    }
    let pred_ponderada = leitor.ler_flag()?;
    let bipred_ponderado = leitor.ler_bits(2)? as u8;
    let qp_init = leitor.ler_se()?;
    let qs_init = leitor.ler_se()?;
    if !(-26..=25).contains(&qp_init) || !(-26..=25).contains(&qs_init) {
        return Err(H264Error::Invalid("qp_init fora da faixa"));
    }
    let qp_croma = leitor.ler_se()?;
    if !(-12..=12).contains(&qp_croma) {
        return Err(H264Error::Invalid("chroma_qp_offset fora da faixa"));
    }
    let deblocking_presente = leitor.ler_flag()?;
    let intra_restrita = leitor.ler_flag()?;
    let redundante_presente = leitor.ler_flag()?;
    let mut transform_8x8 = false;
    let mut matriz_4x4 = sps.scaling_4x4;
    let mut matriz_8x8 = sps.scaling_8x8;
    let mut tem_scaling = sps.tem_scaling;
    let mut qp_croma2 = qp_croma;
    if leitor.tem_mais_rbsp() {
        transform_8x8 = leitor.ler_flag()?;
        if leitor.ler_flag()? {
            // Sem lista no PPS vale a da sequência (regra B da 7.4.2.2).
            le_scaling_matrizes(
                &mut leitor,
                transform_8x8,
                &sps.scaling_4x4,
                &sps.scaling_8x8,
                &mut matriz_4x4,
                &mut matriz_8x8,
            )?;
            tem_scaling = true;
        }
        qp_croma2 = leitor.ler_se()?;
        if !(-12..=12).contains(&qp_croma2) {
            return Err(H264Error::Invalid("second_chroma_qp_offset fora da faixa"));
        }
    }
    Ok(Pps {
        id,
        sps_id,
        cabac,
        ordem_pic_presente,
        num_ref_l0_padrao: num_ref_l0_padrao + 1,
        num_ref_l1_padrao: num_ref_l1_padrao + 1,
        pred_ponderada,
        bipred_ponderado,
        qp_init: qp_init as i8,
        qs_init: qs_init as i8,
        qp_croma: qp_croma as i8,
        qp_croma2: qp_croma2 as i8,
        deblocking_presente,
        intra_restrita,
        redundante_presente,
        transform_8x8,
        scaling_4x4: matriz_4x4,
        scaling_8x8: matriz_8x8,
        tem_scaling,
    })
}

/// Uma operação de modificação de lista de refs (8.2.4.3): `(idc, valor)`,
/// onde `idc` 0/1 carrega `abs_diff_pic_num_minus1` (curto prazo para
/// trás/frente) e 2 `long_term_pic_num` (a DPB pula sem alvo longo).
pub type OpModLista = (u8, u32);

/// Peso de uma referência na tabela de pesos (7.3.3.2).
#[derive(Clone, Debug, Default)]
pub struct PesoRef {
    /// Se o luma veio explícito (senão, `1 << denom` com offset 0).
    pub luma_explicito: bool,
    /// Peso do luma.
    pub peso_luma: i32,
    /// Offset do luma.
    pub offset_luma: i32,
    /// Se o croma veio explícito.
    pub croma_explicito: bool,
    /// Pesos do croma (Cb, Cr).
    pub peso_croma: [i32; 2],
    /// Offsets do croma (Cb, Cr).
    pub offset_croma: [i32; 2],
}

/// Tabela de pesos de predição da fatia (defaults quando ausente).
#[derive(Clone, Debug, Default)]
pub struct Pesos {
    /// `luma_log2_weight_denom`.
    pub denom_luma: u8,
    /// `chroma_log2_weight_denom`.
    pub denom_croma: u8,
    /// Uma entrada por ref ativa de L0.
    pub l0: Vec<PesoRef>,
    /// Uma entrada por ref ativa de L1.
    pub l1: Vec<PesoRef>,
}

/// Uma operação de marcação adaptativa (8.2.5.4): `(op, param)` — op 1
/// carrega `difference_of_pic_nums_minus1`, 2 `long_term_pic_num` (sem
/// efeito aqui); 3/4/5/6 caem em `Unsupported` no parse.
pub type Mmco = (u8, u32);

/// Marcação das refs da imagem atual (8.2.5).
#[derive(Clone, Debug)]
pub enum Marcacao {
    /// Janela deslizante (`adaptive_ref_pic_marking_mode_flag = 0`).
    Deslizante,
    /// Operações adaptativas (terminam antes do `0` final, já consumido).
    Adaptativa(Vec<Mmco>),
    /// IDR: `descarta_anteriores` é `no_output_of_prior_pics_flag`.
    Idr {
        /// `no_output_of_prior_pics_flag`.
        descarta_anteriores: bool,
    },
}

/// Cabeçalho da fatia (7.3.3) até o começo de `slice_data()`.
#[derive(Debug)]
pub struct Fatia {
    /// `first_mb_in_slice`.
    pub primeiro_mb: u32,
    /// `slice_type % 5` (0 P, 1 B, 2 I; SP/SI caem em `Unsupported`).
    pub tipo: u8,
    /// `pic_parameter_set_id`.
    pub pps_id: u32,
    /// `frame_num`.
    pub frame_num: u32,
    /// `pic_order_cnt_lsb` (só POC tipo 0).
    pub poc_lsb: u32,
    /// `delta_pic_order_cnt_bottom` (só POC tipo 0).
    pub delta_poc_bottom: i32,
    /// `delta_pic_order_cnt[0..1]` (só POC tipo 1).
    pub delta_poc: [i32; 2],
    /// `direct_spatial_mv_pred_flag` (só B).
    pub direta_espacial: bool,
    /// Refs ativas em L0 (com override ou o padrão do PPS), `+1` já somado.
    pub num_ref_l0: u32,
    /// Refs ativas em L1 (com override ou o padrão do PPS), `+1` já somado.
    pub num_ref_l1: u32,
    /// Modificações de L0 (8.2.4.3).
    pub mod_l0: Vec<OpModLista>,
    /// Modificações de L1 (só B).
    pub mod_l1: Vec<OpModLista>,
    /// Pesos da fatia (listas vazias quando a tabela não vem).
    pub pesos: Pesos,
    /// Marcação das refs (só quando `ref_idc != 0`).
    pub marcacao: Marcacao,
    /// `cabac_init_idc` (só CABAC).
    pub cabac_init_idc: u8,
    /// `slice_qp_delta`.
    pub qp_delta: i8,
    /// `disable_deblocking_filter_idc` (0 sem o flag do PPS).
    pub deblock_idc: u8,
    /// `slice_alpha_c0_offset_div2`.
    pub alfa_c0: i8,
    /// `slice_beta_offset_div2`.
    pub beta: i8,
    /// Bits do RBSP até `slice_data()` (p/ `slice_data_bit_offset`).
    pub bits_cabecalho: usize,
}

/// Teto de operações num laço de sintaxe (contra fluxo malformado).
const MAX_OPS: u32 = 33;

/// Lê uma modificação de lista de refs (8.2.4.3).
fn le_mod_lista(leitor: &mut LeitorBits<'_>) -> Result<Vec<OpModLista>, H264Error> {
    let mut ops = Vec::new();
    if !leitor.ler_flag()? {
        return Ok(ops);
    }
    loop {
        if ops.len() >= MAX_OPS as usize {
            return Err(H264Error::Invalid("modificação de lista longa demais"));
        }
        let idc = leitor.ler_ue()?;
        if idc == 3 {
            break;
        }
        if idc > 3 {
            return Err(H264Error::Invalid("modificação de lista inválida"));
        }
        let valor = leitor.ler_ue()?;
        ops.push((idc as u8, valor));
    }
    Ok(ops)
}

/// Lê os pesos de uma lista (7.3.3.2): `contagem` entradas na ordem.
fn le_pesos_lista(leitor: &mut LeitorBits<'_>, contagem: u32) -> Result<Vec<PesoRef>, H264Error> {
    let mut pesos = Vec::with_capacity(contagem as usize);
    for _ in 0..contagem {
        let mut peso = PesoRef::default();
        if leitor.ler_flag()? {
            peso.luma_explicito = true;
            peso.peso_luma = leitor.ler_se()?;
            peso.offset_luma = leitor.ler_se()?;
        }
        if leitor.ler_flag()? {
            peso.croma_explicito = true;
            for i in 0..2 {
                peso.peso_croma[i] = leitor.ler_se()?;
                peso.offset_croma[i] = leitor.ler_se()?;
            }
        }
        pesos.push(peso);
    }
    Ok(pesos)
}

/// Lê o cabeçalho da fatia do RBSP da carga (cabeçalho do NAL fora).
pub fn parse_fatia(
    rbsp: &[u8],
    sps: &Sps,
    pps: &Pps,
    ref_idc: u8,
    idr: bool,
) -> Result<Fatia, H264Error> {
    let mut leitor = LeitorBits::novo(rbsp);
    let primeiro_mb = leitor.ler_ue()?;
    let tipo = leitor.ler_ue()? % 5;
    if tipo > 2 {
        return Err(H264Error::Unsupported);
    }
    let tipo = tipo as u8;
    let pps_id = leitor.ler_ue()?;
    let frame_num = leitor.ler_bits(sps.log2_max_frame_num)?;
    // Sem `field_pic_flag` no fluxo: o SPS aceito tem `frame_mbs_only = 1`
    // (entrelaçado cai em `Unsupported` lá), e com ele o flag nem é
    // transmitido — vale 0 inferido.
    if idr {
        leitor.ler_ue()?; // idr_pic_id: consumido, sem uso na VA
    }
    let mut poc_lsb = 0;
    let mut delta_poc_bottom = 0;
    let mut delta_poc = [0i32; 2];
    if sps.poc_tipo == 0 {
        poc_lsb = leitor.ler_bits(sps.log2_max_poc_lsb)?;
        if pps.ordem_pic_presente {
            delta_poc_bottom = leitor.ler_se()?;
        }
    } else if sps.poc_tipo == 1 && !sps.delta_poc_zero {
        delta_poc[0] = leitor.ler_se()?;
        if pps.ordem_pic_presente {
            delta_poc[1] = leitor.ler_se()?;
        }
    }
    if pps.redundante_presente {
        leitor.ler_ue()?; // redundant_pic_cnt: consumido, sem uso na VA
    }
    let mut direta_espacial = false;
    if tipo == 1 {
        direta_espacial = leitor.ler_flag()?;
    }
    let mut num_ref_l0 = pps.num_ref_l0_padrao;
    let mut num_ref_l1 = pps.num_ref_l1_padrao;
    if tipo == 0 || tipo == 1 {
        if leitor.ler_flag()? {
            num_ref_l0 = leitor.ler_ue()? + 1;
            if tipo == 1 {
                num_ref_l1 = leitor.ler_ue()? + 1;
            }
        }
        if num_ref_l0 > 32 || num_ref_l1 > 32 {
            return Err(H264Error::Invalid("refs ativas fora da faixa"));
        }
    }
    let mut mod_l0 = Vec::new();
    let mut mod_l1 = Vec::new();
    if tipo != 2 {
        mod_l0 = le_mod_lista(&mut leitor)?;
        if tipo == 1 {
            mod_l1 = le_mod_lista(&mut leitor)?;
        }
    }
    let mut pesos = Pesos::default();
    let tem_l0 = (pps.pred_ponderada && tipo == 0) || (pps.bipred_ponderado == 1 && tipo == 1);
    let tem_l1 = pps.bipred_ponderado == 1 && tipo == 1;
    // B com bipred implícito (`idc = 2`) não traz tabela: os denoms valem
    // 5/5, como o ffmpeg envia (o driver deriva os pesos sozinho).
    if tipo == 1 && pps.bipred_ponderado == 2 {
        pesos.denom_luma = 5;
        pesos.denom_croma = 5;
    }
    if tem_l0 || tem_l1 {
        let denom_luma = leitor.ler_ue()?;
        let denom_croma = leitor.ler_ue()?;
        if denom_luma > 7 || denom_croma > 7 {
            return Err(H264Error::Invalid("denominador de peso fora da faixa"));
        }
        pesos.denom_luma = denom_luma as u8;
        pesos.denom_croma = denom_croma as u8;
        if tem_l0 {
            pesos.l0 = le_pesos_lista(&mut leitor, num_ref_l0)?;
        }
        if tem_l1 {
            pesos.l1 = le_pesos_lista(&mut leitor, num_ref_l1)?;
        }
    }
    let marcacao = if ref_idc == 0 {
        Marcacao::Deslizante
    } else if idr {
        let descarta_anteriores = leitor.ler_flag()?;
        if leitor.ler_flag()? {
            return Err(H264Error::Unsupported);
        }
        Marcacao::Idr {
            descarta_anteriores,
        }
    } else if leitor.ler_flag()? {
        let mut ops = Vec::new();
        loop {
            if ops.len() >= MAX_OPS as usize {
                return Err(H264Error::Invalid("marcação longa demais"));
            }
            let op = leitor.ler_ue()?;
            if op == 0 {
                break;
            }
            match op {
                1 | 2 => ops.push((op as u8, leitor.ler_ue()?)),
                // 5 (ponto de recuperação) e 3/4/6 (refs longas): o programa
                // cobre; a VA cai para ele sem erro visível.
                3..=6 => return Err(H264Error::Unsupported),
                _ => return Err(H264Error::Invalid("marcação inválida")),
            }
        }
        Marcacao::Adaptativa(ops)
    } else {
        Marcacao::Deslizante
    };
    let mut cabac_init_idc = 0;
    // 7.3.3: o `cabac_init_idc` só é transmitido em fatia P/B — ler em
    // fatia I come o bit do `slice_qp_delta` e desloca o `slice_data()`
    // (o iHD acusava DECODING_ERROR no IDR por 1 bit, ver F8).
    if pps.cabac && tipo != 2 {
        cabac_init_idc = leitor.ler_ue()?;
        if cabac_init_idc > 2 {
            return Err(H264Error::Invalid("cabac_init_idc fora da faixa"));
        }
    }
    let qp_delta = leitor.ler_se()?;
    if !(-26..=25).contains(&qp_delta) {
        return Err(H264Error::Invalid("slice_qp_delta fora da faixa"));
    }
    let mut deblock_idc = 0;
    let mut alfa_c0 = 0;
    let mut beta = 0;
    if pps.deblocking_presente {
        deblock_idc = leitor.ler_ue()?;
        if deblock_idc > 2 {
            return Err(H264Error::Invalid("disable_deblocking fora da faixa"));
        }
        if deblock_idc != 1 {
            alfa_c0 = leitor.ler_se()?;
            beta = leitor.ler_se()?;
            if !(-12..=12).contains(&alfa_c0) || !(-12..=12).contains(&beta) {
                return Err(H264Error::Invalid("offsets de deblocking fora da faixa"));
            }
        }
    }
    Ok(Fatia {
        primeiro_mb,
        tipo,
        pps_id,
        frame_num,
        poc_lsb,
        delta_poc_bottom,
        delta_poc,
        direta_espacial,
        num_ref_l0,
        num_ref_l1,
        mod_l0,
        mod_l1,
        pesos,
        marcacao,
        cabac_init_idc: cabac_init_idc as u8,
        qp_delta: qp_delta as i8,
        deblock_idc: deblock_idc as u8,
        alfa_c0: alfa_c0 as i8,
        beta: beta as i8,
        bits_cabecalho: leitor.posicao(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Junta bits MSB-primeiro para montar SPS de teste.
    struct EscritorBits {
        bytes: Vec<u8>,
        avulsos: u32,
        tem_avulsos: u32,
    }

    impl EscritorBits {
        fn novo() -> Self {
            Self {
                bytes: Vec::new(),
                avulsos: 0,
                tem_avulsos: 0,
            }
        }

        fn bit(&mut self, valor: bool) {
            self.avulsos = (self.avulsos << 1) | u32::from(valor);
            self.tem_avulsos += 1;
            if self.tem_avulsos == 8 {
                self.bytes.push(self.avulsos as u8);
                self.avulsos = 0;
                self.tem_avulsos = 0;
            }
        }

        fn bits(&mut self, valor: u32, n: u32) {
            for i in (0..n).rev() {
                self.bit((valor >> i) & 1 == 1);
            }
        }

        fn byte(&mut self, valor: u8) {
            self.bits(u32::from(valor), 8);
        }

        fn ue(&mut self, valor: u32) {
            let codigo = valor + 1;
            let tamanho = 32 - codigo.leading_zeros();
            for _ in 1..tamanho {
                self.bit(false);
            }
            self.bits(codigo, tamanho);
        }

        fn se(&mut self, valor: i32) {
            let codigo = if valor <= 0 {
                (-valor * 2) as u32
            } else {
                (valor * 2 - 1) as u32
            };
            self.ue(codigo);
        }

        fn fim(mut self) -> Vec<u8> {
            if self.tem_avulsos > 0 {
                self.bytes
                    .push((self.avulsos << (8 - self.tem_avulsos)) as u8);
            }
            self.bytes
        }

        /// Um SPS Main progressivo 40x40 MBs com o resto zerado; o teste
        /// escolhe POC, crop e flags antes de fechar.
        fn sps_base(poc_tipo: u8) -> Self {
            let mut escritor = Self::novo();
            escritor.byte(77); // profile_idc = Main
            escritor.byte(0); // constraints
            escritor.byte(40); // level 4.0
            escritor.ue(0); // sps_id
            escritor.ue(4); // log2_max_frame_num_minus4 (= 8)
            escritor.ue(u32::from(poc_tipo));
            if poc_tipo == 0 {
                escritor.ue(4); // log2_max_poc_lsb_minus4 (= 8)
            } else if poc_tipo == 1 {
                escritor.bit(false); // delta_pic_order_always_zero
                escritor.se(-2); // offset_for_non_ref_pic
                escritor.se(0); // offset_for_top_to_bottom_field
                escritor.ue(0); // num_ref_frames_in_pic_order_cnt_cycle
            }
            escritor.ue(3); // num_ref_frames
            escritor.bit(false); // gaps
            escritor.ue(39); // 40 MBs de largura
            escritor.ue(39); // 40 MBs de altura
            escritor
        }
    }

    #[test]
    fn bitreader_exp_golomb_valores_conhecidos() {
        // ue: 0,1,2,3,4,5 = 1 | 010 | 011 | 00100 | 00101 | 00110.
        let dados = [0xA6u8, 0x42, 0x98];
        let mut leitor = LeitorBits::novo(&dados);
        for esperado in 0..6 {
            assert_eq!(leitor.ler_ue().unwrap(), esperado);
        }
        assert_eq!(leitor.posicao(), 22);
        // se: ue 0,1,2,3,4 = se 0,1,-1,2,-2.
        let mut leitor = LeitorBits::novo(&dados);
        for esperado in [0, 1, -1, 2, -2] {
            assert_eq!(leitor.ler_se().unwrap(), esperado);
        }
        // Bits crus através da fronteira do byte.
        let mut leitor = LeitorBits::novo(&[0b10110011u8, 0b01000000]);
        assert_eq!(leitor.ler_bits(3).unwrap(), 0b101);
        assert_eq!(leitor.ler_bits(8).unwrap(), 0b10011010);
        assert_eq!(leitor.posicao(), 11);
        // Ler além do fim é erro, sem pânico.
        assert!(leitor.ler_bits(6).is_err());
        assert!(LeitorBits::novo(&[]).ler_ue().is_err());
    }

    #[test]
    fn remove_emulation_prevention() {
        let com_prevenção = [
            0, 0, 3, 0, 0, 0, 3, 1, 0, 0, 3, 2, 0, 0, 3, 3, 1, 2, 0, 0, 3,
        ];
        assert_eq!(
            tira_emulation_prevention(&com_prevenção),
            [0, 0, 0, 0, 0, 1, 0, 0, 2, 0, 0, 3, 1, 2, 0, 0]
        );
        // Sem prevenção, passa intacto (inclusive `03` sem o par de zeros).
        assert_eq!(tira_emulation_prevention(&[1, 3, 0, 3]), [1, 3, 0, 3]);
        assert!(tira_emulation_prevention(&[]).is_empty());
    }

    /// A carga do primeiro SPS de `fixture` (cabeçalho do NAL fora, RBSP).
    fn sps_da_fixture(nome: &str) -> Vec<u8> {
        let caminho = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/h264")
            .join(nome);
        let bytes = std::fs::read(&caminho).expect("lê a fixture");
        let nals = divide_nals(&bytes);
        let sps = nals
            .iter()
            .find(|nal| nal.tipo == crate::h264::NAL_SPS)
            .expect("a fixture tem SPS");
        tira_emulation_prevention(&sps.bytes[1..])
    }

    #[test]
    fn sps_main_640_campos() {
        let sps = parse_sps(&sps_da_fixture("main-bf2-640.h264")).unwrap();
        assert_eq!(sps.perfil, 77);
        assert_eq!((sps.largura, sps.altura), (640, 640));
        assert_eq!((sps.mb_largura, sps.mb_altura), (40, 40));
        assert_eq!(sps.poc_tipo, 0);
        assert_eq!(sps.log2_max_frame_num, 4);
        assert_eq!(sps.log2_max_poc_lsb, 6);
        assert_eq!(sps.num_ref_frames, 4);
        // x264 com 2 B-frames: a ordem de saída atrasa 2 no máximo.
        assert_eq!(sps.max_reorder, 2);
        assert!(sps.direct_8x8);
        assert_eq!(sps.crop, [0, 0, 0, 0]);
    }

    #[test]
    fn sps_restricoes_vem_do_fluxo() {
        // O byte de `constraint_set*` decide o perfil VA (o `0x40` é o
        // `constraint_set1_flag` da Baseline contida).
        let main = parse_sps(&sps_da_fixture("main-bf2-640.h264")).unwrap();
        assert_eq!(main.restricoes, 0x40);
        let baseline = parse_sps(&sps_da_fixture("baseline-640.h264")).unwrap();
        assert_eq!(baseline.perfil, 66);
        assert_eq!(baseline.restricoes, 0xC0);
        assert_ne!(baseline.restricoes & 0x40, 0, "baseline contida (cs1)");
        let high = parse_sps(&sps_da_fixture("high-bf3-640.h264")).unwrap();
        assert_eq!(high.restricoes, 0x00);
    }

    #[test]
    fn sps_cropping_aplicado() {
        // 640x640 com 1 unidade de crop em cada lado (4:2:0 progressivo:
        // 2 px por lado na largura e na altura) → 636x636.
        let mut escritor = EscritorBits::sps_base(0);
        escritor.bit(true); // frame_mbs_only
        escritor.bit(true); // direct_8x8
        escritor.bit(true); // frame_cropping
        escritor.ue(1); // left
        escritor.ue(1); // right
        escritor.ue(1); // top
        escritor.ue(1); // bottom
        escritor.bit(false); // vui_parameters_present
        let sps = parse_sps(&escritor.fim()).unwrap();
        assert_eq!((sps.largura, sps.altura), (636, 636));
        assert_eq!(sps.crop, [2, 2, 2, 2]);
    }

    #[test]
    fn tem_mais_rbsp_olha_o_padrao_do_trailing() {
        // Cauda do PPS High: o byte fecha exato (`10001011`), sem zeros
        // de enchimento — conta como dados (ver F9).
        assert!(LeitorBits::novo(&[0x8B]).tem_mais_rbsp());
        // Só parada+enchimento: sem dados.
        assert!(!LeitorBits::novo(&[0x80]).tem_mais_rbsp());
        assert!(!LeitorBits::novo(&[]).tem_mais_rbsp());
        // Dado + trailing no resto do byte: há mais.
        let mut leitor = LeitorBits::novo(&[0b1011_0000]);
        leitor.ler_bits(2).unwrap(); // consome `10` de dado
        assert!(leitor.tem_mais_rbsp());
        // Só o trailing no resto do byte: sem dados.
        let mut leitor = LeitorBits::novo(&[0b1011_0000]);
        leitor.ler_bits(3).unwrap(); // consome `101` de dado
        assert!(!leitor.tem_mais_rbsp());
    }

    /// Monta os bits de `le_scaling_matrizes` com as listas indicadas
    /// como presentes e os deltas de cada lista presente, na ordem.
    fn bits_matrizes(
        presentes_4x4: [bool; 6],
        deltas_4x4: &[Vec<i32>],
        tem_8x8: bool,
        presentes_8x8: [bool; 2],
        deltas_8x8: &[Vec<i32>],
    ) -> Vec<u8> {
        let mut escritor = EscritorBits::novo();
        let mut d4 = deltas_4x4.iter();
        for &presente in &presentes_4x4 {
            escritor.bit(presente);
            if presente {
                for &delta in d4.next().expect("delta da lista 4x4") {
                    escritor.se(delta);
                }
            }
        }
        if tem_8x8 {
            let mut d8 = deltas_8x8.iter();
            for &presente in &presentes_8x8 {
                escritor.bit(presente);
                if presente {
                    for &delta in d8.next().expect("delta da lista 8x8") {
                        escritor.se(delta);
                    }
                }
            }
        }
        escritor.fim()
    }

    /// Um SPS High de 1x1 MBs com o flag geral de matrizes dado e as
    /// listas indicadas como presentes (deltas por lista presente).
    fn sps_high_com_matrizes(
        geral: bool,
        presentes_4x4: [bool; 6],
        deltas_4x4: &[Vec<i32>],
        presentes_8x8: [bool; 2],
        deltas_8x8: &[Vec<i32>],
    ) -> Vec<u8> {
        let mut escritor = EscritorBits::novo();
        escritor.byte(100); // perfil High
        escritor.byte(0); // restrições
        escritor.byte(40); // nível 4.0
        escritor.ue(0); // sps_id
        escritor.ue(1); // croma 4:2:0
        escritor.ue(0); // luma 8 bits
        escritor.ue(0); // croma 8 bits
        escritor.bit(false); // qpprime
        escritor.bit(geral); // seq_scaling_matrix_present_flag
        if geral {
            let mut d4 = deltas_4x4.iter();
            for &presente in &presentes_4x4 {
                escritor.bit(presente);
                if presente {
                    for &delta in d4.next().expect("delta da lista 4x4") {
                        escritor.se(delta);
                    }
                }
            }
            let mut d8 = deltas_8x8.iter();
            for &presente in &presentes_8x8 {
                escritor.bit(presente);
                if presente {
                    for &delta in d8.next().expect("delta da lista 8x8") {
                        escritor.se(delta);
                    }
                }
            }
        }
        escritor.ue(0); // log2_max_frame_num_minus4
        escritor.ue(0); // poc tipo 0
        escritor.ue(0); // log2_max_poc_lsb_minus4
        escritor.ue(1); // num_ref_frames
        escritor.bit(false); // gaps
        escritor.ue(0); // 1 MB de largura
        escritor.ue(0); // 1 MB de altura
        escritor.bit(true); // frame_mbs_only
        escritor.bit(true); // direct_8x8
        escritor.bit(false); // sem crop
        escritor.bit(false); // sem vui
        escritor.fim()
    }

    #[test]
    fn scaling_converte_zigzag_para_raster() {
        // As tabelas cobrem cada posição raster uma vez.
        let mut ordem_4 = ZIGZAG_4X4;
        ordem_4.sort_unstable();
        assert!(ordem_4.iter().enumerate().all(|(i, &v)| i == v));
        let mut ordem_8 = ZIGZAG_8X8;
        ordem_8.sort_unstable();
        assert!(ordem_8.iter().enumerate().all(|(i, &v)| i == v));
        // Lista 0 presente com valores de varredura 8..23 (delta 0 e
        // quinze 1s); a 8x8 presente com 8..71 (delta 0 e 63 1s).
        let deltas_4 = [std::iter::once(0)
            .chain(std::iter::repeat_n(1, 15))
            .collect::<Vec<_>>()];
        let deltas_8 = [std::iter::once(0)
            .chain(std::iter::repeat_n(1, 63))
            .collect::<Vec<_>>()];
        let bits = bits_matrizes(
            [true, false, false, false, false, false],
            &deltas_4,
            true,
            [true, false],
            &deltas_8,
        );
        let mut leitor = LeitorBits::novo(&bits);
        let reserva_4x4 = [[16u8; 16]; 6];
        let reserva_8x8 = [[16u8; 64]; 2];
        let mut matriz_4x4 = [[0u8; 16]; 6];
        let mut matriz_8x8 = [[0u8; 64]; 2];
        le_scaling_matrizes(
            &mut leitor,
            true,
            &reserva_4x4,
            &reserva_8x8,
            &mut matriz_4x4,
            &mut matriz_8x8,
        )
        .unwrap();
        for (j, &destino) in ZIGZAG_4X4.iter().enumerate() {
            assert_eq!(
                matriz_4x4[0][destino],
                8 + j as u8,
                "varredura 4x4 {j} cai no raster {destino}"
            );
        }
        for (j, &destino) in ZIGZAG_8X8.iter().enumerate() {
            assert_eq!(
                matriz_8x8[0][destino],
                8 + j as u8,
                "varredura 8x8 {j} cai no raster {destino}"
            );
        }
    }

    #[test]
    fn scaling_ausente_herda_reserva_regra_b() {
        // Regra B: sem lista no PPS, vale a da sequência — aqui uma
        // reserva marcada (7s), para provar a herança e não o plano.
        let bits = bits_matrizes([false; 6], &[], true, [false, false], &[]);
        let mut leitor = LeitorBits::novo(&bits);
        let reserva_4x4 = [[7u8; 16]; 6];
        let reserva_8x8 = [[7u8; 64]; 2];
        let mut matriz_4x4 = [[0u8; 16]; 6];
        let mut matriz_8x8 = [[0u8; 64]; 2];
        le_scaling_matrizes(
            &mut leitor,
            true,
            &reserva_4x4,
            &reserva_8x8,
            &mut matriz_4x4,
            &mut matriz_8x8,
        )
        .unwrap();
        assert_eq!(matriz_4x4, reserva_4x4);
        assert_eq!(matriz_8x8, reserva_8x8);
    }

    #[test]
    fn scaling_regra_a_usa_padrao_7_2() {
        // Regra A: com o flag geral ligado mas nenhuma lista presente no
        // SPS, valem os padrões da tabela 7-2, não o plano em 16.
        let sps = parse_sps(&sps_high_com_matrizes(
            true,
            [false; 6],
            &[],
            [false, false],
            &[],
        ))
        .unwrap();
        assert!(sps.tem_scaling);
        for lista in &sps.scaling_4x4[..3] {
            assert_eq!(*lista, PADRAO_4X4_INTRA);
        }
        for lista in &sps.scaling_4x4[3..] {
            assert_eq!(*lista, PADRAO_4X4_INTER);
        }
        assert_eq!(sps.scaling_8x8, [PADRAO_8X8_INTRA, PADRAO_8X8_INTER]);
    }

    #[test]
    fn scaling_primeiro_delta_zero_usa_padrao() {
        // `useDefaultScalingMatrixFlag` (primeiro `nextScale == 0,
        // delta -8): vale o padrão 7-2 mesmo com a lista presente.
        let bits = bits_matrizes(
            [true, false, false, false, false, false],
            &[vec![-8]],
            false,
            [false, false],
            &[],
        );
        let mut leitor = LeitorBits::novo(&bits);
        let reserva_4x4 = [[16u8; 16]; 6];
        let reserva_8x8 = [[16u8; 64]; 2];
        let mut matriz_4x4 = [[0u8; 16]; 6];
        let mut matriz_8x8 = [[0u8; 64]; 2];
        le_scaling_matrizes(
            &mut leitor,
            false,
            &reserva_4x4,
            &reserva_8x8,
            &mut matriz_4x4,
            &mut matriz_8x8,
        )
        .unwrap();
        assert_eq!(matriz_4x4[0], PADRAO_4X4_INTRA);
    }

    #[test]
    fn desconhecido_vira_unsupported() {
        // Entrelaçado (`frame_mbs_only = 0`): fora do suportado.
        let mut escritor = EscritorBits::sps_base(0);
        escritor.bit(false); // frame_mbs_only
        let erro = parse_sps(&escritor.fim()).unwrap_err();
        assert_eq!(erro, H264Error::Unsupported);
        // 4:2:2 (perfil 100, `chroma_format_idc = 2`): fora do suportado.
        let mut escritor = EscritorBits::novo();
        escritor.byte(100);
        escritor.byte(0);
        escritor.byte(40);
        escritor.ue(0);
        escritor.ue(2); // chroma_format_idc = 4:2:2
        let erro = parse_sps(&escritor.fim()).unwrap_err();
        assert_eq!(erro, H264Error::Unsupported);
        // Profundidade de 10 bits: fora do suportado.
        let mut escritor = EscritorBits::novo();
        escritor.byte(100);
        escritor.byte(0);
        escritor.byte(40);
        escritor.ue(0);
        escritor.ue(1); // chroma 4:2:0…
        escritor.ue(2); // …mas luma de 10 bits
        let erro = parse_sps(&escritor.fim()).unwrap_err();
        assert_eq!(erro, H264Error::Unsupported);
    }
}
