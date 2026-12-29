//! Ordem de imagem (POC) e buffer de imagens decodificadas (DPB).
//!
//! Puro e sem GPU: calcula o POC de cada fatia (tipos 0/1/2 da seção
//! 8.2.1), monta as listas de referência (8.2.4.2), aplica a marcação
//! (janela deslizante ou MMCO, 8.2.5) e solta os quadros em ordem de
//! apresentação (bumping limitado por `max_num_reorder_frames`). A carga
//! `Q` é genérica: no teste, o índice do quadro; na VA, o quadro lido.

use super::bitstream::{Fatia, Marcacao, Sps};

/// Uma foto guardada na DPB.
pub struct Foto<Q> {
    /// POC do quadro (Top == Bottom: só progressivo).
    pub poc: i32,
    /// `frame_num` do cabeçalho.
    pub frame_num: u32,
    /// Se ainda serve de referência.
    pub referencia: bool,
    /// Se já saiu para apresentação.
    pub saiu: bool,
    /// A imagem (vira `None` ao sair).
    pub quadro: Option<Q>,
    /// A surface VA (vira `None` ao perder a referência).
    pub surface: Option<u32>,
}

/// Uma referência resolvida, pronta para os parâmetros da VA.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FotoRef {
    /// A surface VA da foto (a DPB segue dona: libera depois).
    pub surface: u32,
    /// `frame_num` da foto.
    pub frame_num: u32,
    /// POC da foto.
    pub poc: i32,
}

/// Um quadro pronto para apresentação, em ordem crescente de POC.
pub struct Saida<Q> {
    /// POC do quadro (lido nos testes; a ordem é garantida pela DPB).
    #[allow(dead_code)]
    pub poc: i32,
    /// A imagem.
    pub quadro: Q,
}

/// O `PicNum` de curto prazo (8.2.4.1): `frame_num` com a volta
/// relativa ao atual.
fn pic_num(frame_num: u32, atual: u32, max_frame: u32) -> i32 {
    if frame_num > atual {
        frame_num as i32 - max_frame as i32
    } else {
        frame_num as i32
    }
}

/// A DPB: guarda refs + pendentes, solta em ordem de apresentação.
pub struct Dpb<Q> {
    fotos: Vec<Foto<Q>>,
    prev_msb: i32,
    prev_lsb: u32,
    prev_frame_num: u32,
    prev_frame_offset: i32,
    poc_tipo: u8,
    max_frame: u32,
    max_lsb: u32,
    offset_nao_ref: i32,
    offset_top_bottom: i32,
    offset_ciclos: Vec<i32>,
    max_reorder: usize,
    max_refs: usize,
}

impl<Q> Dpb<Q> {
    /// Começa vazia pelos parâmetros da sequência.
    pub fn novo(sps: &Sps) -> Self {
        Self {
            fotos: Vec::new(),
            prev_msb: 0,
            prev_lsb: 0,
            prev_frame_num: 0,
            prev_frame_offset: 0,
            poc_tipo: sps.poc_tipo,
            max_frame: 1 << sps.log2_max_frame_num,
            max_lsb: if sps.poc_tipo == 0 {
                1 << sps.log2_max_poc_lsb
            } else {
                0
            },
            offset_nao_ref: sps.offset_nao_ref,
            offset_top_bottom: sps.offset_top_bottom,
            offset_ciclos: sps.offset_ciclos.clone(),
            max_reorder: sps.max_reorder as usize,
            max_refs: sps.num_ref_frames as usize,
        }
    }

    /// O POC do quadro atual (8.2.1, só quadros; atualiza o estado —
    /// chamar uma vez por imagem, com a primeira fatia).
    pub fn calcula_poc(&mut self, fatia: &Fatia, idr: bool, ref_idc: u8) -> i32 {
        match self.poc_tipo {
            0 => self.poc_tipo0(fatia, idr),
            1 => self.poc_tipo1(fatia, idr, ref_idc),
            _ => self.poc_tipo2(fatia, idr),
        }
    }

    /// POC tipo 0 (8.2.1.1).
    fn poc_tipo0(&mut self, fatia: &Fatia, idr: bool) -> i32 {
        let (base_msb, base_lsb) = if idr {
            (0, 0)
        } else {
            (self.prev_msb, self.prev_lsb)
        };
        let lsb = fatia.poc_lsb;
        let metade = self.max_lsb / 2;
        let msb = if lsb < base_lsb && base_lsb - lsb >= metade {
            base_msb + self.max_lsb as i32
        } else if lsb > base_lsb && lsb - base_lsb > metade {
            base_msb - self.max_lsb as i32
        } else {
            base_msb
        };
        let topo = msb + lsb as i32;
        let poc = topo.min(topo + fatia.delta_poc_bottom);
        self.prev_msb = msb;
        self.prev_lsb = lsb;
        poc
    }

    /// `FrameNumOffset` dos tipos 1/2 (8.2.1.2, sem MMCO 5 — rejeitado).
    fn frame_offset(&self, fatia: &Fatia, idr: bool) -> i32 {
        if idr {
            0
        } else if fatia.frame_num < self.prev_frame_num {
            self.prev_frame_offset + self.max_frame as i32
        } else {
            self.prev_frame_offset
        }
    }

    /// POC tipo 1 (8.2.1.2).
    fn poc_tipo1(&mut self, fatia: &Fatia, idr: bool, ref_idc: u8) -> i32 {
        let offset = self.frame_offset(fatia, idr);
        let mut esperada = 0i64;
        let mut abs_frame = if self.offset_ciclos.is_empty() {
            0
        } else {
            offset as i64 + i64::from(fatia.frame_num)
        };
        if ref_idc == 0 && abs_frame > 0 {
            abs_frame -= 1;
        }
        if abs_frame > 0 {
            let ciclos = self.offset_ciclos.len() as i64;
            let voltas = (abs_frame - 1) / ciclos;
            let resto = ((abs_frame - 1) % ciclos) as usize;
            esperada = voltas * self.offset_ciclos.iter().map(|o| *o as i64).sum::<i64>();
            esperada += self.offset_ciclos[..=resto]
                .iter()
                .map(|o| *o as i64)
                .sum::<i64>();
        }
        if ref_idc == 0 {
            esperada += i64::from(self.offset_nao_ref);
        }
        let topo = esperada + i64::from(fatia.delta_poc[0]);
        let base = esperada + i64::from(fatia.delta_poc[1]) + i64::from(self.offset_top_bottom);
        self.prev_frame_num = fatia.frame_num;
        self.prev_frame_offset = offset;
        topo.min(base).clamp(i32::MIN as i64, i32::MAX as i64) as i32
    }

    /// POC tipo 2 (8.2.1.3).
    fn poc_tipo2(&mut self, fatia: &Fatia, idr: bool) -> i32 {
        // O offset sai antes de atualizar o anterior (recalcular depois
        // compararia o `frame_num` com ele mesmo e perderia a volta).
        let offset = self.frame_offset(fatia, idr);
        self.prev_frame_num = fatia.frame_num;
        self.prev_frame_offset = offset;
        if idr {
            0
        } else {
            2 * (offset + fatia.frame_num as i32)
        }
    }

    /// As listas de refs da fatia (8.2.4.2, L0 e L1 — vazias em fatia I),
    /// com as modificações do cabeçalho aplicadas e cortadas nos ativos.
    /// Chamar antes de inserir o atual.
    pub fn listas_ref(&self, fatia: &Fatia, poc_atual: i32) -> (Vec<FotoRef>, Vec<FotoRef>) {
        if fatia.tipo == 2 {
            return (Vec::new(), Vec::new());
        }
        let mut refs: Vec<&Foto<Q>> = self.fotos.iter().filter(|f| f.referencia).collect();
        let mut l0;
        let mut l1 = Vec::new();
        if fatia.tipo == 0 {
            // P: PicNum descendente (8.2.4.2.2).
            refs.sort_by_key(|f| -pic_num(f.frame_num, fatia.frame_num, self.max_frame));
            l0 = Self::como_refs(&refs);
        } else {
            // B: passado descendente + futuro ascendente, e o espelho (8.2.4.2.3/4).
            let mut antes: Vec<&Foto<Q>> = refs
                .iter()
                .copied()
                .filter(|f| f.poc <= poc_atual)
                .collect();
            antes.sort_by_key(|f| -f.poc);
            let mut depois: Vec<&Foto<Q>> =
                refs.iter().copied().filter(|f| f.poc > poc_atual).collect();
            depois.sort_by_key(|f| f.poc);
            l0 = Self::como_refs(&antes);
            l0.extend(Self::como_refs(&depois));
            // L1 (8.2.4.2.4): futuro ascendente + passado descendente
            // (o `depois` já está ascendente, o `antes` descendente).
            l1 = Self::como_refs(&depois);
            l1.extend(Self::como_refs(&antes));
        }
        l0 = Self::aplica_mod(
            &l0,
            &fatia.mod_l0,
            fatia.frame_num,
            self.max_frame,
            fatia.num_ref_l0 as usize,
        );
        if fatia.tipo == 1 {
            l1 = Self::aplica_mod(
                &l1,
                &fatia.mod_l1,
                fatia.frame_num,
                self.max_frame,
                fatia.num_ref_l1 as usize,
            );
        } else {
            l1.truncate(fatia.num_ref_l1 as usize);
        }
        (l0, l1)
    }

    /// As fotos como refs (só com surface — ref sem surface não existe;
    /// se um dia faltar, sai da lista e a VA acusa no envio).
    fn como_refs(fotos: &[&Foto<Q>]) -> Vec<FotoRef> {
        fotos
            .iter()
            .filter_map(|f| {
                f.surface.map(|surface| FotoRef {
                    surface,
                    frame_num: f.frame_num,
                    poc: f.poc,
                })
            })
            .collect()
    }

    /// Aplica a modificação de lista (8.2.4.3) com a semântica do
    /// ffmpeg: `idc = 0` subtrai e `idc = 1` SOMA no `pred` (curto prazo
    /// para frente — `idc = 2` é que mira longa); o alvo envolve módulo
    /// `MaxFrameNum` e é procurado por `frame_num` na lista inicial
    /// inteira; cada acerto INSERE uma cópia na posição da vez,
    /// deslocando o resto à direita dentro dos ativos (a lista cresce
    /// com duplicatas, sem buraco inválido). O x264 conta com isso: toda
    /// P da high-bf3 reafirma a cabeça com `(0, MaxFrameNum-1)`, que
    /// envolve e duplica a primeira ref. Alvo ausente é pulado sem
    /// consumir o índice (decoder leniente); `idc = 2` sempre pula (a
    /// marcação longa cai em `Unsupported` no parse, sem longa na DPB).
    fn aplica_mod(
        inicial: &[FotoRef],
        ops: &[super::bitstream::OpModLista],
        frame_num: u32,
        max_frame: u32,
        ativos: usize,
    ) -> Vec<FotoRef> {
        let mut lista = inicial.to_vec();
        let mut pred = i64::from(frame_num);
        let mut destino = 0usize;
        for &(idc, valor) in ops {
            if destino >= ativos {
                break;
            }
            if idc == 2 {
                continue;
            }
            if idc == 0 {
                pred -= i64::from(valor) + 1;
            } else {
                pred += i64::from(valor) + 1;
            }
            let alvo = pred.rem_euclid(i64::from(max_frame)) as u32;
            let Some(foto) = inicial.iter().find(|r| r.frame_num == alvo).copied() else {
                continue;
            };
            lista.insert(destino.min(lista.len()), foto);
            destino += 1;
        }
        lista.truncate(ativos);
        lista
    }

    /// Todas as refs de curto prazo, da mais nova à mais antiga
    /// (p/ `ReferenceFrames` da VA): PicNum descendente relativo ao atual,
    /// que segue a novidade mesmo com a volta do `frame_num`.
    pub fn refs_curtas(&self, frame_num: u32) -> Vec<FotoRef> {
        let mut refs: Vec<&Foto<Q>> = self.fotos.iter().filter(|f| f.referencia).collect();
        refs.sort_by_key(|f| -pic_num(f.frame_num, frame_num, self.max_frame));
        Self::como_refs(&refs)
    }

    /// Desmarca a ref de `PicNum` alvo (MMCO 1): some a surface; sem
    /// quadro pendente, some a entrada.
    fn desmarca(&mut self, alvo: i64, frame_num: u32, livres: &mut Vec<u32>) -> bool {
        let pos = self.fotos.iter().position(|f| {
            f.referencia && pic_num(f.frame_num, frame_num, self.max_frame) as i64 == alvo
        });
        let Some(pos) = pos else {
            return false;
        };
        self.fotos[pos].referencia = false;
        if let Some(surface) = self.fotos[pos].surface.take() {
            livres.push(surface);
        }
        if self.fotos[pos].saiu {
            self.fotos.remove(pos);
        }
        true
    }

    /// Insere o quadro decodificado (IDR esvazia primeiro; depois a
    /// marcação, o bumping): devolve `(saídas em ordem, surfaces livres)`.
    pub fn insere(
        &mut self,
        fatia: &Fatia,
        idr: bool,
        ref_idc: u8,
        poc: i32,
        quadro: Q,
        surface: u32,
    ) -> Result<(Vec<Saida<Q>>, Vec<u32>), crate::h264::H264Error> {
        use crate::h264::H264Error;
        let mut saidas = Vec::new();
        let mut livres = Vec::new();
        let referencia = ref_idc != 0;
        if idr {
            // 8.2.5.2: tudo perde a referência; o pendente sai em ordem
            // (ou descarta, com o flag).
            let descarta = matches!(
                &fatia.marcacao,
                Marcacao::Idr {
                    descarta_anteriores: true
                }
            );
            self.fotos.sort_by_key(|f| f.poc);
            for mut foto in self.fotos.drain(..) {
                if !descarta && let Some(quadro) = foto.quadro.take() {
                    saidas.push(Saida {
                        poc: foto.poc,
                        quadro,
                    });
                }
                if let Some(surface) = foto.surface.take() {
                    livres.push(surface);
                }
            }
        } else if referencia {
            match &fatia.marcacao {
                Marcacao::Deslizante => {
                    // 8.2.5.3: cheia, esquece a mais antiga (menor PicNum).
                    let refs = self.fotos.iter().filter(|f| f.referencia).count();
                    if refs >= self.max_refs.max(1) {
                        let alvo = self
                            .fotos
                            .iter()
                            .filter(|f| f.referencia)
                            .map(|f| pic_num(f.frame_num, fatia.frame_num, self.max_frame) as i64)
                            .min();
                        if let Some(alvo) = alvo {
                            self.desmarca(alvo, fatia.frame_num, &mut livres);
                        }
                    }
                }
                Marcacao::Adaptativa(ops) => {
                    // 8.2.5.4: op 1 esquece, op 2 não tem longa aqui.
                    for &(op, param) in ops {
                        if op == 1 {
                            let alvo = fatia.frame_num as i64 - (param as i64 + 1);
                            if !self.desmarca(alvo, fatia.frame_num, &mut livres) {
                                return Err(H264Error::Invalid("MMCO mira ref ausente"));
                            }
                        }
                    }
                }
                Marcacao::Idr { .. } => {}
            }
        }
        self.fotos.push(Foto {
            poc,
            frame_num: fatia.frame_num,
            referencia,
            saiu: false,
            quadro: Some(quadro),
            surface: Some(surface),
        });
        // Bumping: pendente além do limite solta o menor POC primeiro.
        while self.fotos.iter().filter(|f| !f.saiu).count() > self.max_reorder {
            let pos = self
                .fotos
                .iter()
                .enumerate()
                .filter(|(_, f)| !f.saiu)
                .min_by_key(|(_, f)| f.poc)
                .map(|(pos, _)| pos);
            let Some(pos) = pos else {
                break;
            };
            let mut foto = self.fotos.remove(pos);
            foto.saiu = true;
            if let Some(quadro) = foto.quadro.take() {
                saidas.push(Saida {
                    poc: foto.poc,
                    quadro,
                });
            }
            if foto.referencia {
                self.fotos.push(foto);
            } else if let Some(surface) = foto.surface.take() {
                livres.push(surface);
            }
        }
        Ok((saidas, livres))
    }

    /// No fim do fluxo: tudo que falta, em ordem de POC (surfaces junto).
    pub fn drena(&mut self) -> (Vec<Saida<Q>>, Vec<u32>) {
        let mut saidas = Vec::new();
        let mut livres = Vec::new();
        self.fotos.sort_by_key(|f| f.poc);
        for mut foto in self.fotos.drain(..) {
            if let Some(quadro) = foto.quadro.take() {
                saidas.push(Saida {
                    poc: foto.poc,
                    quadro,
                });
            }
            if let Some(surface) = foto.surface.take() {
                livres.push(surface);
            }
        }
        (saidas, livres)
    }
}

#[cfg(test)]
mod tests {
    use super::super::bitstream::{divide_nals, parse_fatia, parse_pps, parse_sps};
    use super::*;

    /// As fatias de `fixture` em ordem de decodificação: cada uma com
    /// `(idr, ref_idc, cabeçalho)`, e o SPS/PPS do fluxo.
    fn fatias_da_fixture(nome: &str) -> (Sps, Vec<(bool, u8, Fatia)>) {
        let caminho = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/h264")
            .join(nome);
        let bytes = std::fs::read(&caminho).expect("lê a fixture");
        let nals = divide_nals(&bytes);
        let rbsp = |nal: &super::super::bitstream::NalCru<'_>| {
            super::super::bitstream::tira_emulation_prevention(&nal.bytes[1..])
        };
        let sps = parse_sps(&rbsp(
            nals.iter()
                .find(|nal| nal.tipo == crate::h264::NAL_SPS)
                .unwrap(),
        ))
        .unwrap();
        let pps = parse_pps(
            &rbsp(
                nals.iter()
                    .find(|nal| nal.tipo == crate::h264::NAL_PPS)
                    .unwrap(),
            ),
            &sps,
        )
        .unwrap();
        let mut fatias = Vec::new();
        for (indice, nal) in nals
            .iter()
            .filter(|nal| (1..=5).contains(&nal.tipo))
            .enumerate()
        {
            let idr = nal.tipo == crate::h264::NAL_IDR;
            match parse_fatia(&rbsp(nal), &sps, &pps, nal.ref_idc, idr) {
                Ok(fatia) => fatias.push((idr, nal.ref_idc, fatia)),
                Err(erro) => panic!(
                    "{nome} fatia {indice} (tipo {}, ref {}): {erro:?}",
                    nal.tipo, nal.ref_idc
                ),
            }
        }
        (sps, fatias)
    }

    #[test]
    fn poc_ordena_saida_com_b_frames() {
        // Só cabeçalhos, sem GPU: a DPB recebe na ordem do arquivo e
        // solta em ordem crescente de POC, sem perder nem repetir.
        let (sps, fatias) = fatias_da_fixture("main-bf2-640.h264");
        assert_eq!(fatias.len(), 45);
        let mut dpb = Dpb::novo(&sps);
        let mut pocs = Vec::new();
        for (indice, (idr, ref_idc, fatia)) in fatias.iter().enumerate() {
            let poc = dpb.calcula_poc(fatia, *idr, *ref_idc);
            let (saidas, _) = dpb.insere(fatia, *idr, *ref_idc, poc, indice, 0).unwrap();
            pocs.extend(saidas.iter().map(|saida| saida.poc));
        }
        let (saidas, _) = dpb.drena();
        pocs.extend(saidas.iter().map(|saida| saida.poc));
        assert_eq!(pocs.len(), 45);
        // O fluxo tem 2 IDRs (o POC recomeça): cada sequência sai em
        // POC estritamente crescente, sem perder nem repetir.
        let mut segmentos: Vec<Vec<i32>> = vec![Vec::new()];
        for poc in &pocs {
            let cai = segmentos.last().unwrap().last().is_some_and(|u| poc <= u);
            if cai {
                segmentos.push(Vec::new());
            }
            segmentos.last_mut().unwrap().push(*poc);
        }
        assert_eq!(segmentos.len(), 2, "um segmento por IDR: {pocs:?}");
        assert_eq!((segmentos[0].len(), segmentos[1].len()), (30, 15));
        for segmento in &segmentos {
            assert!(
                segmento.windows(2).all(|par| par[0] < par[1]),
                "POC crescente no segmento: {segmento:?}"
            );
        }
    }

    #[test]
    fn fluxo_completo_das_fixtures() {
        // As 3 fixtures passam inteiras só pelos cabeçalhos (POC, listas
        // de refs, marcação, bumping): 45 quadros cada, em segmentos de
        // POC crescente — inclusive o POC tipo 2 do baseline. Nenhuma
        // fatia usa construção fora da VA (MMCO 5, refs longas, SP/SI).
        for (nome, tamanhos) in [
            ("main-bf2-640.h264", [30, 15]),
            ("baseline-640.h264", [30, 15]),
            ("high-bf3-640.h264", [45, 0]),
        ] {
            let (sps, fatias) = fatias_da_fixture(nome);
            assert_eq!(fatias.len(), 45, "{nome}");
            let mut dpb = Dpb::novo(&sps);
            let mut pocs = Vec::new();
            for (indice, (idr, ref_idc, fatia)) in fatias.iter().enumerate() {
                let poc = dpb.calcula_poc(fatia, *idr, *ref_idc);
                dpb.listas_ref(fatia, poc);
                let (saidas, _) = dpb.insere(fatia, *idr, *ref_idc, poc, indice, 0).unwrap();
                pocs.extend(saidas.iter().map(|saida| saida.poc));
            }
            let (saidas, _) = dpb.drena();
            pocs.extend(saidas.iter().map(|saida| saida.poc));
            assert_eq!(pocs.len(), 45, "{nome}");
            // Segmenta pelos tombos de POC (cada IDR recomeça do 0).
            let mut cortes = vec![0usize];
            for (i, par) in pocs.windows(2).enumerate() {
                if par[1] <= par[0] {
                    cortes.push(i + 1);
                }
            }
            cortes.push(45);
            let lens: Vec<usize> = cortes.windows(2).map(|c| c[1] - c[0]).collect();
            if tamanhos[1] == 0 {
                assert_eq!(lens, [45], "{nome}: {pocs:?}");
            } else {
                assert_eq!(lens, tamanhos, "{nome}: {pocs:?}");
            }
        }
    }

    #[test]
    fn lista_ref_ordena_por_frame_num_e_poc() {
        // DPB de mentira (POC tipo 0, `max_frame = 16`): P lista por
        // PicNum descendente (com a volta), B por POC passado/futuro.
        let caminho = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/h264/main-bf2-640.h264");
        let bytes = std::fs::read(&caminho).expect("lê a fixture");
        let nals = divide_nals(&bytes);
        let rbsp = |tipo: u8| {
            let nal = nals.iter().find(|nal| nal.tipo == tipo).unwrap();
            super::super::bitstream::tira_emulation_prevention(&nal.bytes[1..])
        };
        let sps = parse_sps(&rbsp(crate::h264::NAL_SPS)).unwrap();
        let pps = parse_pps(&rbsp(crate::h264::NAL_PPS), &sps).unwrap();
        // Fatias reais só pelo formato; o teste monta a DPB à mão.
        let fatias: Vec<(bool, u8, Fatia)> = nals
            .iter()
            .filter(|nal| (1..=5).contains(&nal.tipo))
            .map(|nal| {
                let idr = nal.tipo == crate::h264::NAL_IDR;
                let fatia = parse_fatia(
                    &super::super::bitstream::tira_emulation_prevention(&nal.bytes[1..]),
                    &sps,
                    &pps,
                    nal.ref_idc,
                    idr,
                )
                .unwrap();
                (idr, nal.ref_idc, fatia)
            })
            .collect();
        let mut dpb = Dpb::novo(&sps);
        // Alimenta as 6 primeiras (IDR + P/Bs): refs fn 0..5 na DPB.
        for (indice, (idr, ref_idc, fatia)) in fatias.iter().take(6).enumerate() {
            let poc = dpb.calcula_poc(fatia, *idr, *ref_idc);
            dpb.insere(fatia, *idr, *ref_idc, poc, indice, indice as u32)
                .unwrap();
        }
        // Uma P com frame_num 6: L0 em PicNum descendente (5,4,3,…).
        let mut fatia_p = Fatia {
            primeiro_mb: 0,
            tipo: 0,
            pps_id: 0,
            frame_num: 6,
            poc_lsb: 0,
            delta_poc_bottom: 0,
            delta_poc: [0, 0],
            direta_espacial: false,
            num_ref_l0: 4,
            num_ref_l1: 1,
            mod_l0: Vec::new(),
            mod_l1: Vec::new(),
            pesos: Default::default(),
            marcacao: Marcacao::Deslizante,
            cabac_init_idc: 0,
            qp_delta: 0,
            deblock_idc: 0,
            alfa_c0: 0,
            beta: 0,
            bits_cabecalho: 0,
        };
        let (l0, l1) = dpb.listas_ref(&fatia_p, 12);
        assert!(l1.is_empty());
        let fns: Vec<u32> = l0.iter().map(|r| r.frame_num).collect();
        let mut ordenados = fns.clone();
        ordenados.sort_unstable_by(|a, b| b.cmp(a));
        assert_eq!(fns, ordenados, "P: PicNum descendente");
        // Modificação puxa a ref de PicNum 3 para a frente.
        fatia_p.mod_l0 = vec![(0, 2)]; // 6 - (2+1) = 3
        let (l0m, _) = dpb.listas_ref(&fatia_p, 12);
        assert_eq!(l0m[0].frame_num, 3);
        // Uma B: L0 passado-desc + futuro-asc, L1 o espelho.
        fatia_p.tipo = 1;
        fatia_p.mod_l0.clear();
        fatia_p.num_ref_l1 = 2;
        let (bl0, bl1) = dpb.listas_ref(&fatia_p, 7);
        assert!(!bl0.is_empty() && !bl1.is_empty());
        let pocs_l0: Vec<i32> = bl0.iter().map(|r| r.poc).collect();
        let pasado: Vec<i32> = pocs_l0.iter().copied().filter(|p| *p <= 7).collect();
        let mut decresc = pasado.clone();
        decresc.sort_unstable_by(|a, b| b.cmp(a));
        assert_eq!(pasado, decresc, "B L0: passado descendente");
        let primeiro_futuro = pocs_l0.iter().position(|p| *p > 7);
        if let Some(pos) = primeiro_futuro {
            let futuro = &pocs_l0[pos..];
            let mut cresc = futuro.to_vec();
            cresc.sort_unstable();
            assert_eq!(futuro, &cresc, "B L0: futuro ascendente");
        }
        // L1 (8.2.4.2.4): futuro ascendente + passado descendente — com
        // refs nos POCs 0/4/8/10 e o atual em 7, dá [8, 10] no corte 2.
        let pocs_l1: Vec<i32> = bl1.iter().map(|r| r.poc).collect();
        assert_eq!(pocs_l1, [8, 10], "B L1: futuro ascendente primeiro");
    }

    /// Uma fatia P sintética de `frame_num` (só o que a DPB lê: tipo,
    /// contagens e marcação deslizante).
    fn fatia_p_sintetica(frame_num: u32) -> Fatia {
        Fatia {
            primeiro_mb: 0,
            tipo: 0,
            pps_id: 0,
            frame_num,
            poc_lsb: 0,
            delta_poc_bottom: 0,
            delta_poc: [0, 0],
            direta_espacial: false,
            num_ref_l0: 1,
            num_ref_l1: 1,
            mod_l0: Vec::new(),
            mod_l1: Vec::new(),
            pesos: Default::default(),
            marcacao: Marcacao::Deslizante,
            cabac_init_idc: 0,
            qp_delta: 0,
            deblock_idc: 0,
            alfa_c0: 0,
            beta: 0,
            bits_cabecalho: 0,
        }
    }

    #[test]
    fn dpb_igual_ao_ffmpeg_nas_22_primeiras() {
        // A DPB (POC, listas L0/L1, `ReferenceFrames`, marcação) nas 22
        // primeiras imagens da main, byte a byte contra o trace do ffmpeg
        // na mesma GPU (`ff.trace.*`; POC do trace menos 65536). Surfaces
        // são ids locais: compara só `(frame_num, poc)`.
        /// Uma imagem esperada: `(poc, frame_num, L0, L1, refs)`.
        type Esperada = (
            i32,
            u32,
            &'static [(u32, i32)],
            &'static [(u32, i32)],
            &'static [(u32, i32)],
        );
        let esperadas: &[Esperada] = &[
            (0, 0, &[], &[], &[]),
            (4, 1, &[(0, 0)], &[], &[(0, 0)]),
            (2, 2, &[(0, 0)], &[(1, 4)], &[(1, 4), (0, 0)]),
            (8, 2, &[(1, 4)], &[], &[(1, 4), (0, 0)]),
            (6, 3, &[(1, 4)], &[(2, 8)], &[(2, 8), (1, 4), (0, 0)]),
            (10, 3, &[(2, 8)], &[], &[(2, 8), (1, 4), (0, 0)]),
            (12, 4, &[(3, 10)], &[], &[(3, 10), (2, 8), (1, 4), (0, 0)]),
            (16, 5, &[(4, 12)], &[], &[(4, 12), (3, 10), (2, 8), (1, 4)]),
            (14, 6, &[(4, 12)], &[(5, 16)], &[(5, 16), (4, 12), (3, 10)]),
            (20, 6, &[(5, 16)], &[], &[(5, 16), (4, 12), (3, 10)]),
            (18, 7, &[(5, 16)], &[(6, 20)], &[(6, 20), (5, 16), (4, 12)]),
            (26, 7, &[(6, 20)], &[], &[(6, 20), (5, 16), (4, 12)]),
            (
                22,
                8,
                &[(6, 20)],
                &[(7, 26)],
                &[(7, 26), (6, 20), (5, 16), (4, 12)],
            ),
            (24, 9, &[(8, 22)], &[(7, 26)], &[(8, 22), (7, 26), (6, 20)]),
            (30, 9, &[(7, 26)], &[], &[(8, 22), (7, 26), (6, 20)]),
            (28, 10, &[(7, 26)], &[(9, 30)], &[(9, 30), (8, 22), (7, 26)]),
            (36, 10, &[(9, 30)], &[], &[(9, 30), (8, 22), (7, 26)]),
            (
                32,
                11,
                &[(9, 30)],
                &[(10, 36)],
                &[(10, 36), (9, 30), (8, 22), (7, 26)],
            ),
            (
                34,
                12,
                &[(11, 32)],
                &[(10, 36)],
                &[(11, 32), (10, 36), (9, 30)],
            ),
            (40, 12, &[(10, 36)], &[], &[(11, 32), (10, 36), (9, 30)]),
            (
                38,
                13,
                &[(10, 36)],
                &[(12, 40)],
                &[(12, 40), (11, 32), (10, 36)],
            ),
            (46, 13, &[(12, 40)], &[], &[(12, 40), (11, 32), (10, 36)]),
        ];
        let (sps, fatias) = fatias_da_fixture("main-bf2-640.h264");
        let mut dpb = Dpb::novo(&sps);
        for (indice, (idr, ref_idc, fatia)) in fatias.iter().take(22).enumerate() {
            let poc = dpb.calcula_poc(fatia, *idr, *ref_idc);
            let (l0, l1) = dpb.listas_ref(fatia, poc);
            let refs = dpb.refs_curtas(fatia.frame_num);
            let achata = |lista: Vec<FotoRef>| {
                lista
                    .iter()
                    .map(|r| (r.frame_num, r.poc))
                    .collect::<Vec<_>>()
            };
            let (poc_e, fn_e, l0_e, l1_e, refs_e) = &esperadas[indice];
            assert_eq!(fatia.frame_num, *fn_e, "au{indice}: frame_num");
            assert_eq!(poc, *poc_e, "au{indice}: poc");
            assert_eq!(achata(l0), l0_e.to_vec(), "au{indice}: L0");
            assert_eq!(achata(l1), l1_e.to_vec(), "au{indice}: L1");
            assert_eq!(achata(refs), refs_e.to_vec(), "au{indice}: refs");
            dpb.insere(fatia, *idr, *ref_idc, poc, indice, indice as u32)
                .unwrap();
        }
    }

    #[test]
    fn listas_iniciais_seguem_a_8_2_4_2() {
        // Sem modificação de lista, a cabeça das listas é a da norma em
        // TODAS as fatias das 3 fixtures: P puxa o maior PicNum; B puxa
        // em L0 o passado mais próximo e em L1 o futuro mais próximo.
        for nome in [
            "main-bf2-640.h264",
            "baseline-640.h264",
            "high-bf3-640.h264",
        ] {
            let (sps, fatias) = fatias_da_fixture(nome);
            let max_frame = 1u32 << sps.log2_max_frame_num;
            let mut dpb = Dpb::novo(&sps);
            for (indice, (idr, ref_idc, fatia)) in fatias.iter().enumerate() {
                let poc = dpb.calcula_poc(fatia, *idr, *ref_idc);
                let (l0, l1) = dpb.listas_ref(fatia, poc);
                let refs = dpb.refs_curtas(fatia.frame_num);
                let pic_num = |f: u32| {
                    if f > fatia.frame_num {
                        f as i32 - max_frame as i32
                    } else {
                        f as i32
                    }
                };
                if fatia.tipo == 0 && fatia.mod_l0.is_empty() && !refs.is_empty() {
                    let maior = refs.iter().map(|r| pic_num(r.frame_num)).max().unwrap();
                    assert_eq!(
                        pic_num(l0[0].frame_num),
                        maior,
                        "{nome} au{indice}: L0 abre no maior PicNum"
                    );
                }
                if fatia.tipo == 1 && fatia.num_ref_l0 > 0 && fatia.mod_l0.is_empty() {
                    let passado = refs.iter().filter(|r| r.poc <= poc).map(|r| r.poc).max();
                    if let Some(p) = passado {
                        assert_eq!(
                            l0[0].poc, p,
                            "{nome} au{indice}: L0 abre no passado próximo"
                        );
                    }
                }
                if fatia.tipo == 1 && fatia.num_ref_l1 > 0 && fatia.mod_l1.is_empty() {
                    let futuro = refs.iter().filter(|r| r.poc > poc).map(|r| r.poc).min();
                    let passado = refs.iter().filter(|r| r.poc <= poc).map(|r| r.poc).max();
                    // L1 = futuro crescente + passado decrescente: abre no
                    // futuro mais próximo, ou no passado próximo sem futuro.
                    let esperado = futuro.or(passado).expect("alguma ref para a L1");
                    assert_eq!(l1[0].poc, esperado, "{nome} au{indice}: L1 abre certo");
                }
                dpb.insere(fatia, *idr, *ref_idc, poc, indice, indice as u32)
                    .unwrap();
            }
        }
    }

    /// Uma DPB com as refs `(frame_num, poc)` dadas (quadro/surface
    /// sintéticos; Deslizante, sem expulsar: até 4 refs com folga).
    fn dpb_com_refs(sps: &Sps, refs: &[(u32, i32)]) -> Dpb<usize> {
        let mut dpb = Dpb::novo(sps);
        for (indice, &(frame_num, poc)) in refs.iter().enumerate() {
            let fatia = fatia_p_sintetica(frame_num);
            dpb.insere(&fatia, false, 1, poc, indice, 100 + indice as u32)
                .unwrap();
        }
        dpb
    }

    /// Uma fatia P com as modificações de L0 dadas (o resto sintético).
    fn fatia_p_mods(frame_num: u32, num_ref_l0: u32, mods: Vec<(u8, u32)>) -> Fatia {
        Fatia {
            frame_num,
            num_ref_l0,
            mod_l0: mods,
            ..fatia_p_sintetica(frame_num)
        }
    }

    /// A L0 como pares `(frame_num, poc)` (surface é id local).
    fn achata_lista(l0: &[FotoRef]) -> Vec<(u32, i32)> {
        l0.iter().map(|r| (r.frame_num, r.poc)).collect()
    }

    #[test]
    fn mod_lista_reafirma_duplicando_a_cabeca() {
        // Padrão x264 da high au03 (P fn 2, refs fn 0/1): `[(0,0),(0,15),
        // (0,0)]` — a 2ª op (`pred - 16`) envolve módulo `MaxFrameNum` e
        // reafirma a mesma ref, e cada op INSERE deslocando à direita
        // (cópia, como o ffmpeg): a L0 enche os 3 ativos com a fn 1
        // duplicada, sem buraco inválido para a VA.
        let (sps, _) = fatias_da_fixture("high-bf3-640.h264");
        let dpb = dpb_com_refs(&sps, &[(0, 0), (1, 4)]);
        let fatia = fatia_p_mods(2, 3, vec![(0, 0), (0, 15), (0, 0)]);
        let (l0, _) = dpb.listas_ref(&fatia, 8);
        assert_eq!(achata_lista(&l0), [(1, 4), (1, 4), (0, 0)]);
    }

    #[test]
    fn mod_lista_idc1_soma_e_envolve() {
        // Padrão x264 da high au14 (P fn 9): `[(0,1),(0,15),(1,0),(0,1)]`
        // — `idc = 1` é curto prazo para frente (SOMA, 8.2.4.3.2), não
        // longo prazo; com a volta módulo 16 as 4 ops acertam (7, 7, 8,
        // 6): `[(7,26),(7,26),(8,22),(6,20)]`, como o trace do ffmpeg.
        let (sps, _) = fatias_da_fixture("high-bf3-640.h264");
        let dpb = dpb_com_refs(&sps, &[(6, 20), (7, 26), (8, 22)]);
        let fatia = fatia_p_mods(9, 4, vec![(0, 1), (0, 15), (1, 0), (0, 1)]);
        let (l0, _) = dpb.listas_ref(&fatia, 30);
        assert_eq!(
            achata_lista(&l0),
            [(7, 26), (7, 26), (8, 22), (6, 20)]
        );
    }

    #[test]
    fn mod_lista_idc1_puro_soma() {
        // `idc = 1` mínimo: atual fn 8, `[(0,1),(1,0)]` acerta fn 6
        // (`8-2`) e depois fn 7 (`6+1`), inserindo cada uma na sua vez.
        let (sps, _) = fatias_da_fixture("high-bf3-640.h264");
        let dpb = dpb_com_refs(&sps, &[(5, 50), (6, 60), (7, 70)]);
        let fatia = fatia_p_mods(8, 3, vec![(0, 1), (1, 0)]);
        let (l0, _) = dpb.listas_ref(&fatia, 80);
        assert_eq!(achata_lista(&l0), [(6, 60), (7, 70), (7, 70)]);
    }

    #[test]
    fn mod_lista_sem_alvo_pula_sem_consumir_indice() {
        // Alvo fora da DPB é pulado (decoder leniente) SEM consumir o
        // índice de inserção: `[(0,50),(0,14)]` na fn 8 erra a fn 5 e
        // depois acerta a fn 6 na posição 0 (não na 1).
        let (sps, _) = fatias_da_fixture("high-bf3-640.h264");
        let dpb = dpb_com_refs(&sps, &[(6, 60), (7, 70)]);
        let fatia = fatia_p_mods(8, 2, vec![(0, 50), (0, 14)]);
        let (l0, _) = dpb.listas_ref(&fatia, 80);
        assert_eq!(achata_lista(&l0), [(6, 60), (7, 70)]);
    }

    #[test]
    fn mod_lista_idc2_longo_prazo_e_pulado() {
        // `idc = 2` mira refs longas: sem nenhuma na DPB, pula sem mexer
        // no `pred` (a op seguinte parte do mesmo `pred`).
        let (sps, _) = fatias_da_fixture("high-bf3-640.h264");
        let dpb = dpb_com_refs(&sps, &[(6, 60), (7, 70)]);
        let fatia = fatia_p_mods(8, 2, vec![(2, 0), (0, 1)]);
        let (l0, _) = dpb.listas_ref(&fatia, 80);
        assert_eq!(achata_lista(&l0), [(6, 60), (7, 70)]);
    }

    #[test]
    fn mod_lista_com_volta_de_frame_num() {
        // Padrão x264 da high au26 (P fn 0, após a volta 15→0):
        // `[(0,0),(0,15),(0,1),(1,0)]` mira (15, 15, 13, 14) no espaço de
        // `frame_num` (módulo 16): `[(15,50),(15,50),(13,46),(14,42)]`.
        let (sps, _) = fatias_da_fixture("high-bf3-640.h264");
        let dpb = dpb_com_refs(&sps, &[(13, 46), (14, 42), (15, 50)]);
        let fatia = fatia_p_mods(0, 4, vec![(0, 0), (0, 15), (0, 1), (1, 0)]);
        let (l0, _) = dpb.listas_ref(&fatia, 58);
        assert_eq!(
            achata_lista(&l0),
            [(15, 50), (15, 50), (13, 46), (14, 42)]
        );
    }

    #[test]
    fn modificacao_high_au14_resolve_com_a_volta() {
        // A high au14 (P fn 9) carrega `[(0,1),(0,15),(1,0),(0,1)]`: com a
        // volta módulo 16 e o `idc = 1` somando, as 4 ops acertam as fns
        // (7, 7, 8, 6) — a L0 cheia, como o trace do ffmpeg.
        let (sps, fatias) = fatias_da_fixture("high-bf3-640.h264");
        let mut dpb = Dpb::novo(&sps);
        for (indice, (idr, ref_idc, fatia)) in fatias.iter().enumerate().take(15) {
            let poc = dpb.calcula_poc(fatia, *idr, *ref_idc);
            if indice == 14 {
                assert_eq!((fatia.frame_num, fatia.tipo), (9, 0));
                assert_eq!(fatia.mod_l0, [(0, 1), (0, 15), (1, 0), (0, 1)]);
                let (l0, _) = dpb.listas_ref(fatia, poc);
                assert_eq!(
                    achata_lista(&l0),
                    [(7, 26), (7, 26), (8, 22), (6, 20)],
                    "au14: volta + idc1 resolve as 4 ops"
                );
                return;
            }
            dpb.insere(fatia, *idr, *ref_idc, poc, indice, indice as u32)
                .unwrap();
        }
        unreachable!("a au14 existe na fixture");
    }

    #[test]
    fn pesos_b_implicita_usam_denom_5() {
        // B com `weighted_bipred_idc = 2` não traz tabela de pesos no
        // fluxo (predição implícita): o ffmpeg envia `luma/chroma_log2_
        // weight_denom = 5` (trace da high, 24 Bs); P com tabela explícita
        // mantém os valores do fluxo (0/0 na high).
        let (_, fatias) = fatias_da_fixture("high-bf3-640.h264");
        for (indice, (_, _, fatia)) in fatias.iter().enumerate() {
            if fatia.tipo == 1 {
                assert_eq!(
                    (fatia.pesos.denom_luma, fatia.pesos.denom_croma),
                    (5, 5),
                    "au{indice}: B implícita com denom 5/5"
                );
                assert!(fatia.pesos.l0.is_empty() && fatia.pesos.l1.is_empty());
            } else if fatia.tipo == 0 {
                assert_eq!(
                    (fatia.pesos.denom_luma, fatia.pesos.denom_croma),
                    (0, 0),
                    "au{indice}: P mantém o fluxo"
                );
            }
        }
    }

    #[test]
    fn l0_da_high_igual_ao_ffmpeg() {
        // As L0 das 18 fatias P da high-bf3, `(frame_num, poc)` contra o
        // trace do ffmpeg na mesma GPU (decode order; POC sem o +65536) —
        // mais 2 Bs de guarda (a B-ref au12 e a au28 com L1 dupla).
        let (sps, fatias) = fatias_da_fixture("high-bf3-640.h264");
        let esperadas: &[(usize, &[(u32, i32)])] = &[
            (3, &[(1, 4), (1, 4), (0, 0)]),
            (5, &[(2, 8), (2, 8), (1, 4), (0, 0)]),
            (6, &[(3, 10), (3, 10), (2, 8), (1, 4), (0, 0)]),
            (7, &[(4, 12), (4, 12), (3, 10), (2, 8), (1, 4)]),
            (9, &[(5, 16), (5, 16), (4, 12), (3, 10)]),
            (11, &[(6, 20), (6, 20), (5, 16), (4, 12)]),
            (14, &[(7, 26), (7, 26), (8, 22), (6, 20)]),
            (16, &[(9, 30), (9, 30), (7, 26), (8, 22)]),
            (19, &[(10, 36), (10, 36), (11, 32), (9, 30)]),
            (21, &[(12, 40), (12, 40), (10, 36), (11, 32)]),
            (24, &[(13, 46), (13, 46), (14, 42), (12, 40)]),
            (26, &[(15, 50), (15, 50), (13, 46), (14, 42)]),
            (30, &[(0, 58), (0, 58), (1, 54), (15, 50)]),
            (34, &[(2, 66), (2, 66), (3, 62), (0, 58)]),
            (36, &[(4, 70), (4, 70), (2, 66), (3, 62)]),
            (38, &[(5, 74), (5, 74), (4, 70), (2, 66)]),
            (40, &[(6, 78), (6, 78), (5, 74), (4, 70)]),
            (42, &[(7, 82), (7, 82), (6, 78), (5, 74)]),
        ];
        let mut dpb = Dpb::novo(&sps);
        for (indice, (idr, ref_idc, fatia)) in fatias.iter().enumerate() {
            let poc = dpb.calcula_poc(fatia, *idr, *ref_idc);
            let (l0, l1) = dpb.listas_ref(fatia, poc);
            if indice == 12 {
                assert_eq!(achata_lista(&l0), [(6, 20), (5, 16), (4, 12)], "au12 L0");
                assert_eq!(achata_lista(&l1), [(7, 26)], "au12 L1");
            }
            if indice == 28 {
                assert_eq!(achata_lista(&l0), [(15, 50)], "au28 L0");
                assert_eq!(achata_lista(&l1), [(1, 54), (0, 58)], "au28 L1");
            }
            if let Some((_, quero)) = esperadas.iter().find(|(i, _)| *i == indice) {
                assert_eq!(fatia.tipo, 0, "au{indice} é P");
                assert_eq!(achata_lista(&l0), quero.to_vec(), "au{indice}: L0");
            }
            dpb.insere(fatia, *idr, *ref_idc, poc, indice, indice as u32)
                .unwrap();
        }
    }

    #[test]
    fn tmp_despejo_high() {
        // TEMPORÁRIO (diagnóstico F10): despeja parse + DPB da high-bf3.
        let (sps, fatias) = fatias_da_fixture("high-bf3-640.h264");
        eprintln!(
            "SPS perfil={} log2fn={} poc_tipo={} num_ref={} max_reorder={}",
            sps.perfil, sps.log2_max_frame_num, sps.poc_tipo, sps.num_ref_frames, sps.max_reorder
        );
        let mut dpb = Dpb::novo(&sps);
        for (i, (idr, ref_idc, f)) in fatias.iter().enumerate() {
            let poc = dpb.calcula_poc(f, *idr, *ref_idc);
            let (l0, l1) = dpb.listas_ref(f, poc);
            let refs = dpb.refs_curtas(f.frame_num);
            let ach = |v: Vec<super::FotoRef>| {
                v.iter().map(|r| (r.frame_num, r.poc)).collect::<Vec<_>>()
            };
            eprintln!(
                "au{i:02} idr={idr} ref={ref_idc} tipo={} fn={} poc={poc:3} nL0={} nL1={} modL0={:?} modL1={:?} mmco={:?} denom={}/{}\n     refs={:?}\n     L0={:?} L1={:?}",
                f.tipo, f.frame_num, f.num_ref_l0, f.num_ref_l1, f.mod_l0, f.mod_l1, f.marcacao, f.pesos.denom_luma, f.pesos.denom_croma,
                ach(refs), ach(l0), ach(l1),
            );
            dpb.insere(f, *idr, *ref_idc, poc, i, i as u32).unwrap();
        }
    }

    #[test]
    fn refs_curtas_ordena_por_novidade_com_volta() {
        // Com a volta do `frame_num` (`max_frame = 16`): refs fn 14, 15
        // do ciclo antigo + fn 0 do novo — para o atual fn 1, a ordem é
        // [0, 15, 14] (PicNum descendente = novidade), não [15, 14, 0].
        let (sps, _) = fatias_da_fixture("main-bf2-640.h264");
        let mut dpb = Dpb::novo(&sps);
        for (indice, (frame_num, poc)) in [(14, 40), (15, 42), (0, 44)].iter().enumerate() {
            let fatia = fatia_p_sintetica(*frame_num);
            dpb.insere(&fatia, false, 1, *poc, indice, *frame_num)
                .unwrap();
        }
        let fns: Vec<u32> = dpb.refs_curtas(1).iter().map(|r| r.frame_num).collect();
        assert_eq!(fns, [0, 15, 14]);
    }
}
