use std::borrow::Cow;
use std::sync::{Arc, Mutex};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde_json::{json, Value};
use talune_protocol::{image_limits, methods, video_limits};
use tauri::http::{header, HeaderValue, Method, Request, Response, StatusCode};
use tokio::sync::Semaphore;

use super::engine::{self, EngineError};

pub const ESQUEMA: &str = "talune-cover";

const PEDIDOS_SIMULTANEOS: usize = 4;
const CACHE_DO_WEBVIEW: &str = "private, max-age=3600";
const MIMES_DE_IMAGEM: [&str; 5] = [
    "image/jpeg",
    "image/png",
    "image/webp",
    "image/avif",
    "image/gif",
];
const MIME_DE_VIDEO: &str = "video/mp4";
const PNG_SINTETICO: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

static PORTAO: Semaphore = Semaphore::const_new(PEDIDOS_SIMULTANEOS);
static ULTIMO_VIDEO: Mutex<Option<(String, Arc<Vec<u8>>)>> = Mutex::new(None);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pedido {
    Imagem { image_id: String, size: u32 },
    Video { video_id: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Corpo {
    pub mime: &'static str,
    pub bytes: Arc<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intervalo {
    Completo,
    Parcial { inicio: usize, fim: usize },
    Invalido,
}

pub fn decodificar_percentual(texto: &str) -> Option<String> {
    let bytes = texto.as_bytes();
    let mut saida = Vec::with_capacity(bytes.len());
    let mut posicao = 0;
    while posicao < bytes.len() {
        if bytes[posicao] == b'%' {
            let alto = hexadecimal(*bytes.get(posicao + 1)?)?;
            let baixo = hexadecimal(*bytes.get(posicao + 2)?)?;
            saida.push(alto * 16 + baixo);
            posicao += 3;
        } else {
            saida.push(bytes[posicao]);
            posicao += 1;
        }
    }
    String::from_utf8(saida).ok()
}

fn hexadecimal(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

pub fn interpretar(caminho: &str, consulta: Option<&str>) -> Result<Pedido, StatusCode> {
    if consulta.is_some() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let decodificado = decodificar_percentual(caminho).ok_or(StatusCode::BAD_REQUEST)?;
    let relativo = decodificado
        .strip_prefix('/')
        .ok_or(StatusCode::BAD_REQUEST)?;
    let (tipo, resto) = relativo.split_once('/').ok_or(StatusCode::BAD_REQUEST)?;
    match tipo {
        "image" => {
            let (lado, image_id) = resto.split_once('/').ok_or(StatusCode::BAD_REQUEST)?;
            let size = lado_valido(lado)?;
            if !image_limits::is_ticket(image_id) && !image_limits::is_template_id(image_id) {
                return Err(StatusCode::BAD_REQUEST);
            }
            Ok(Pedido::Imagem {
                image_id: image_id.to_owned(),
                size,
            })
        }
        "video" => {
            if !video_limits::is_video_id(resto) {
                return Err(StatusCode::BAD_REQUEST);
            }
            Ok(Pedido::Video {
                video_id: resto.to_owned(),
            })
        }
        _ => Err(StatusCode::BAD_REQUEST),
    }
}

fn lado_valido(lado: &str) -> Result<u32, StatusCode> {
    if lado.is_empty() || !lado.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let size: u32 = lado.parse().map_err(|_| StatusCode::BAD_REQUEST)?;
    if image_limits::is_size(size) {
        Ok(size)
    } else {
        Err(StatusCode::BAD_REQUEST)
    }
}

pub fn intervalo(cabecalho: Option<&str>, tamanho: usize) -> Intervalo {
    let Some(valor) = cabecalho else {
        return Intervalo::Completo;
    };
    let Some(faixa) = valor.trim().strip_prefix("bytes=") else {
        return Intervalo::Completo;
    };
    if faixa.contains(',') || tamanho == 0 {
        return Intervalo::Completo;
    }
    let Some((inicio, fim)) = faixa.split_once('-') else {
        return Intervalo::Completo;
    };
    let (inicio, fim) = (inicio.trim(), fim.trim());
    let ultimo = tamanho - 1;
    if inicio.is_empty() {
        let Some(sufixo) = numero(fim) else {
            return Intervalo::Completo;
        };
        if sufixo == 0 {
            return Intervalo::Invalido;
        }
        return Intervalo::Parcial {
            inicio: tamanho.saturating_sub(sufixo),
            fim: ultimo,
        };
    }
    let Some(inicio) = numero(inicio) else {
        return Intervalo::Completo;
    };
    let fim = if fim.is_empty() {
        ultimo
    } else {
        match numero(fim) {
            Some(fim) => fim.min(ultimo),
            None => return Intervalo::Completo,
        }
    };
    if inicio > fim || inicio >= tamanho {
        return Intervalo::Invalido;
    }
    Intervalo::Parcial { inicio, fim }
}

fn numero(texto: &str) -> Option<usize> {
    if texto.is_empty() || !texto.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    texto.parse().ok()
}

pub fn mime_permitido(pedido: &Pedido, mime: &str) -> Option<&'static str> {
    let candidatos: &[&'static str] = match pedido {
        Pedido::Imagem { .. } => &MIMES_DE_IMAGEM,
        Pedido::Video { .. } => &[MIME_DE_VIDEO],
    };
    candidatos
        .iter()
        .copied()
        .find(|conhecido| *conhecido == mime)
}

pub fn status_do_erro(codigo: &str) -> StatusCode {
    match codigo {
        "invalid_request" => StatusCode::BAD_REQUEST,
        "not_found" => StatusCode::NOT_FOUND,
        "rate_limited" => StatusCode::TOO_MANY_REQUESTS,
        "engine_timeout" => StatusCode::GATEWAY_TIMEOUT,
        "engine_unavailable" => StatusCode::SERVICE_UNAVAILABLE,
        _ => StatusCode::BAD_GATEWAY,
    }
}

fn resposta_invalida() -> EngineError {
    EngineError::new("engine_protocol", "resposta de mídia inválida", false)
}

pub fn corpo_de(pedido: &Pedido, resultado: &Value) -> Result<Corpo, EngineError> {
    let mime = resultado
        .get("mime")
        .and_then(Value::as_str)
        .and_then(|mime| mime_permitido(pedido, mime))
        .ok_or_else(resposta_invalida)?;
    let codificado = resultado
        .get("data_base64")
        .and_then(Value::as_str)
        .ok_or_else(resposta_invalida)?;
    let bytes = STANDARD
        .decode(codificado)
        .map_err(|_| resposta_invalida())?;
    if bytes.is_empty() {
        return Err(resposta_invalida());
    }
    Ok(Corpo {
        mime,
        bytes: Arc::new(bytes),
    })
}

fn corpo_sintetico(pedido: &Pedido) -> Result<Corpo, EngineError> {
    match pedido {
        Pedido::Imagem { .. } => {
            let resultado = json!({"mime": "image/png", "data_base64": PNG_SINTETICO});
            corpo_de(pedido, &resultado)
        }
        Pedido::Video { .. } => Err(EngineError::new(
            "not_found",
            "capa animada indisponível",
            false,
        )),
    }
}

fn video_em_cache(video_id: &str) -> Option<Corpo> {
    let guarda = ULTIMO_VIDEO.lock().unwrap_or_else(|erro| erro.into_inner());
    guarda
        .as_ref()
        .filter(|(chave, _)| chave == video_id)
        .map(|(_, bytes)| Corpo {
            mime: MIME_DE_VIDEO,
            bytes: bytes.clone(),
        })
}

fn guardar_video(video_id: &str, corpo: &Corpo) {
    let mut guarda = ULTIMO_VIDEO.lock().unwrap_or_else(|erro| erro.into_inner());
    *guarda = Some((video_id.to_owned(), corpo.bytes.clone()));
}

async fn obter(pedido: &Pedido) -> Result<Corpo, EngineError> {
    if engine::fake_enabled() {
        return corpo_sintetico(pedido);
    }
    if let Pedido::Video { video_id } = pedido {
        if let Some(corpo) = video_em_cache(video_id) {
            return Ok(corpo);
        }
    }
    let _vaga = PORTAO
        .acquire()
        .await
        .map_err(|_| EngineError::new("engine_unavailable", "fila de capas encerrada", true))?;
    let (metodo, parametros) = match pedido {
        Pedido::Imagem { image_id, size } => (
            methods::IMAGE_GET,
            json!({"image_id": image_id, "size": size}),
        ),
        Pedido::Video { video_id } => (methods::VIDEO_GET, json!({"video_id": video_id})),
    };
    let resultado = engine::request(metodo, parametros).await?;
    let corpo = corpo_de(pedido, &resultado)?;
    if let Pedido::Video { video_id } = pedido {
        guardar_video(video_id, &corpo);
    }
    Ok(corpo)
}

fn vazia(status: StatusCode) -> Response<Cow<'static, [u8]>> {
    let mut resposta = Response::new(Cow::Borrowed(&[][..]));
    *resposta.status_mut() = status;
    resposta
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    resposta
}

pub fn montar(
    corpo: &Corpo,
    apenas_cabecalho: bool,
    faixa: Option<&str>,
) -> Response<Cow<'static, [u8]>> {
    let total = corpo.bytes.len();
    let (status, inicio, fim, intervalo_servido) = match intervalo(faixa, total) {
        Intervalo::Completo => (StatusCode::OK, 0, total, None),
        Intervalo::Parcial { inicio, fim } => (
            StatusCode::PARTIAL_CONTENT,
            inicio,
            fim + 1,
            Some((inicio, fim)),
        ),
        Intervalo::Invalido => {
            let mut resposta = vazia(StatusCode::RANGE_NOT_SATISFIABLE);
            if let Ok(valor) = HeaderValue::from_str(&format!("bytes */{total}")) {
                resposta.headers_mut().insert(header::CONTENT_RANGE, valor);
            }
            return resposta;
        }
    };
    let fatia = &corpo.bytes[inicio..fim];
    let conteudo = if apenas_cabecalho {
        Cow::Borrowed(&[][..])
    } else {
        Cow::Owned(fatia.to_vec())
    };
    let mut resposta = Response::new(conteudo);
    *resposta.status_mut() = status;
    let cabecalhos = resposta.headers_mut();
    cabecalhos.insert(header::CONTENT_TYPE, HeaderValue::from_static(corpo.mime));
    cabecalhos.insert(header::CONTENT_LENGTH, HeaderValue::from(fatia.len()));
    cabecalhos.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    cabecalhos.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(CACHE_DO_WEBVIEW),
    );
    cabecalhos.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    if let Some((primeiro, ultimo)) = intervalo_servido {
        if let Ok(valor) = HeaderValue::from_str(&format!("bytes {primeiro}-{ultimo}/{total}")) {
            cabecalhos.insert(header::CONTENT_RANGE, valor);
        }
    }
    resposta
}

pub async fn atender(requisicao: Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
    let metodo = requisicao.method().clone();
    if metodo != Method::GET && metodo != Method::HEAD {
        return vazia(StatusCode::METHOD_NOT_ALLOWED);
    }
    let uri = requisicao.uri();
    let pedido = match interpretar(uri.path(), uri.query()) {
        Ok(pedido) => pedido,
        Err(status) => return vazia(status),
    };
    let faixa = requisicao
        .headers()
        .get(header::RANGE)
        .and_then(|valor| valor.to_str().ok())
        .map(str::to_owned);
    match obter(&pedido).await {
        Ok(corpo) => montar(&corpo, metodo == Method::HEAD, faixa.as_deref()),
        Err(erro) => vazia(status_do_erro(&erro.code)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn imagem(image_id: &str, size: u32) -> Pedido {
        Pedido::Imagem {
            image_id: image_id.to_owned(),
            size,
        }
    }

    fn video(video_id: &str) -> Pedido {
        Pedido::Video {
            video_id: video_id.to_owned(),
        }
    }

    fn corpo(mime: &'static str, bytes: &[u8]) -> Corpo {
        Corpo {
            mime,
            bytes: Arc::new(bytes.to_vec()),
        }
    }

    #[test]
    fn decodifica_percentual_com_barra_dois_pontos_e_rejeita_o_invalido() {
        assert_eq!(
            decodificar_percentual("/image%2F320%2Faa%2Fbb").as_deref(),
            Some("/image/320/aa/bb")
        );
        assert_eq!(
            decodificar_percentual("t%3Aabc%2fdef").as_deref(),
            Some("t:abc/def")
        );
        assert_eq!(
            decodificar_percentual("sem-codigo").as_deref(),
            Some("sem-codigo")
        );
        for ruim in ["%", "%2", "%zz", "%2G", "%ff%fe", "%c3%28"] {
            assert_eq!(decodificar_percentual(ruim), None, "{ruim}");
        }
    }

    #[test]
    fn interpreta_capa_por_molde_e_por_ticket_na_escada() {
        assert_eq!(
            interpretar("/image%2F320%2Faa%2Fbb%2Fcc", None),
            Ok(imagem("aa/bb/cc", 320))
        );
        assert_eq!(
            interpretar("/image%2F1280%2Ft%3A00112233445566778899aabbccddeeff", None),
            Ok(imagem("t:00112233445566778899aabbccddeeff", 1280))
        );
        assert_eq!(
            interpretar("/image/80/aa/bb", None),
            Ok(imagem("aa/bb", 80))
        );
        for size in image_limits::SIZES {
            assert_eq!(
                interpretar(&format!("/image/{size}/aa"), None),
                Ok(imagem("aa", *size))
            );
        }
    }

    #[test]
    fn interpreta_video_por_molde() {
        assert_eq!(
            interpretar("/video%2Faa%2Fbb%2Fcc", None),
            Ok(video("aa/bb/cc"))
        );
        assert_eq!(interpretar("/video/aa", None), Ok(video("aa")));
    }

    #[test]
    fn recusa_com_400_tudo_que_nao_e_id_nem_lado_da_escada() {
        let ruins = [
            "/",
            "",
            "image",
            "/image",
            "/image/320",
            "/image/320/",
            "/image//aa",
            "/image/0/aa",
            "/image/100/aa",
            "/image/1500/aa",
            "/image/+320/aa",
            "/image/-320/aa",
            "/image/320.0/aa",
            "/image/99999999999999999999/aa",
            "/image/320/aa//bb",
            "/image/320/../etc/passwd",
            "/image/320/aa-bb",
            "/image/320/aa.jpg",
            "/image/320/t:short",
            "/image/320/t:00112233445566778899AABBCCDDEEFF",
            "/image%2F320%2Fhttps%3A%2F%2Fresources.tidal.com%2Fimages%2Fa%2Fb%2F1x1.jpg",
            "/image%2F320%2Fhttps%3A%2F%2Fimages.tidal.com%2F0%2Fa%3Ftoken%3Dx",
            "/image/320/%252e%252e",
            "/video",
            "/video/",
            "/video/aa//bb",
            "/video/t:00112233445566778899aabbccddeeff",
            "/video%2Fhttps%3A%2F%2Fresources.tidal.com%2Fvideos%2Fa%2F640x640.mp4",
            "/audio/aa",
            "/IMAGE/320/aa",
            "/image%2F320%2Faa%00",
            "/image%zz",
        ];
        for caminho in ruins {
            assert_eq!(
                interpretar(caminho, None),
                Err(StatusCode::BAD_REQUEST),
                "{caminho}"
            );
        }
        assert_eq!(
            interpretar("/image/320/aa", Some("x=1")),
            Err(StatusCode::BAD_REQUEST)
        );
        assert_eq!(
            interpretar("/video/aa", Some("")),
            Err(StatusCode::BAD_REQUEST)
        );
        let longo = format!("/image/320/{}", "a".repeat(257));
        assert_eq!(interpretar(&longo, None), Err(StatusCode::BAD_REQUEST));
    }

    #[test]
    fn intervalo_cobre_aberto_fechado_sufixo_e_invalido() {
        assert_eq!(intervalo(None, 10), Intervalo::Completo);
        assert_eq!(
            intervalo(Some("bytes=0-"), 10),
            Intervalo::Parcial { inicio: 0, fim: 9 }
        );
        assert_eq!(
            intervalo(Some("bytes=2-5"), 10),
            Intervalo::Parcial { inicio: 2, fim: 5 }
        );
        assert_eq!(
            intervalo(Some("bytes=2-500"), 10),
            Intervalo::Parcial { inicio: 2, fim: 9 }
        );
        assert_eq!(
            intervalo(Some("bytes=-4"), 10),
            Intervalo::Parcial { inicio: 6, fim: 9 }
        );
        assert_eq!(
            intervalo(Some("bytes=-500"), 10),
            Intervalo::Parcial { inicio: 0, fim: 9 }
        );
        assert_eq!(intervalo(Some("bytes=-0"), 10), Intervalo::Invalido);
        assert_eq!(intervalo(Some("bytes=10-"), 10), Intervalo::Invalido);
        assert_eq!(intervalo(Some("bytes=5-2"), 10), Intervalo::Invalido);
        assert_eq!(intervalo(Some("bytes=20-30"), 10), Intervalo::Invalido);
    }

    #[test]
    fn intervalo_ignora_cabecalho_malformado_ou_multiplo() {
        for valor in [
            "items=0-1",
            "bytes",
            "bytes=",
            "bytes=-",
            "bytes=a-b",
            "bytes=1-b",
            "bytes=0-1,3-4",
            "bytes=+1-2",
            "",
        ] {
            assert_eq!(intervalo(Some(valor), 10), Intervalo::Completo, "{valor}");
        }
        assert_eq!(intervalo(Some("bytes=0-1"), 0), Intervalo::Completo);
    }

    #[test]
    fn mime_so_sai_da_lista_fechada_e_do_tipo_do_recurso() {
        for mime in MIMES_DE_IMAGEM {
            assert_eq!(mime_permitido(&imagem("aa", 320), mime), Some(mime));
            assert_eq!(mime_permitido(&video("aa"), mime), None);
        }
        assert_eq!(mime_permitido(&video("aa"), "video/mp4"), Some("video/mp4"));
        assert_eq!(mime_permitido(&imagem("aa", 320), "video/mp4"), None);
        for ruim in [
            "",
            "text/html",
            "image/svg+xml",
            "image/png; charset=x",
            "IMAGE/PNG",
            "image/png\r\nX-Evil: 1",
        ] {
            assert_eq!(mime_permitido(&imagem("aa", 320), ruim), None, "{ruim}");
        }
    }

    #[test]
    fn erro_do_engine_vira_status_sem_corpo() {
        assert_eq!(status_do_erro("invalid_request"), StatusCode::BAD_REQUEST);
        assert_eq!(status_do_erro("not_found"), StatusCode::NOT_FOUND);
        assert_eq!(
            status_do_erro("rate_limited"),
            StatusCode::TOO_MANY_REQUESTS
        );
        assert_eq!(
            status_do_erro("engine_timeout"),
            StatusCode::GATEWAY_TIMEOUT
        );
        assert_eq!(
            status_do_erro("engine_unavailable"),
            StatusCode::SERVICE_UNAVAILABLE
        );
        for outro in ["internal", "engine_protocol", "unsupported_method", ""] {
            assert_eq!(status_do_erro(outro), StatusCode::BAD_GATEWAY, "{outro}");
        }
        let resposta = vazia(status_do_erro("not_found"));
        assert_eq!(resposta.status(), StatusCode::NOT_FOUND);
        assert!(resposta.body().is_empty());
        assert_eq!(
            resposta.headers().get(header::CACHE_CONTROL).unwrap(),
            "no-store"
        );
    }

    #[test]
    fn corpo_decodifica_base64_e_recusa_mime_ou_dado_invalido() {
        let ok = corpo_de(
            &imagem("aa", 320),
            &json!({"mime": "image/png", "data_base64": PNG_SINTETICO}),
        )
        .unwrap();
        assert_eq!(ok.mime, "image/png");
        assert_eq!(&ok.bytes[1..4], b"PNG");

        let mp4 = corpo_de(
            &video("aa"),
            &json!({"mime": "video/mp4", "data_base64": "AAAAGGZ0eXBpc29tAAAAAGlzb21tcDQx"}),
        )
        .unwrap();
        assert_eq!(&mp4.bytes[4..8], b"ftyp");

        for resultado in [
            json!({"mime": "text/html", "data_base64": PNG_SINTETICO}),
            json!({"mime": "video/mp4", "data_base64": PNG_SINTETICO}),
            json!({"mime": "image/png", "data_base64": "not base64!"}),
            json!({"mime": "image/png", "data_base64": ""}),
            json!({"mime": "image/png"}),
            json!({"data_base64": PNG_SINTETICO}),
            json!({"mime": 3, "data_base64": PNG_SINTETICO}),
            Value::Null,
        ] {
            let erro = corpo_de(&imagem("aa", 320), &resultado).unwrap_err();
            assert_eq!(erro.code, "engine_protocol", "{resultado}");
            assert!(!erro.retryable);
        }
    }

    #[test]
    fn fake_devolve_png_para_imagem_e_404_para_video() {
        let imagem = corpo_sintetico(&imagem("aa", 320)).unwrap();
        assert_eq!(imagem.mime, "image/png");
        assert_eq!(&imagem.bytes[1..4], b"PNG");
        let erro = corpo_sintetico(&video("aa")).unwrap_err();
        assert_eq!(status_do_erro(&erro.code), StatusCode::NOT_FOUND);
    }

    #[test]
    fn resposta_completa_leva_tipo_tamanho_e_cabecalhos_de_seguranca() {
        let resposta = montar(&corpo("image/png", b"0123456789"), false, None);
        assert_eq!(resposta.status(), StatusCode::OK);
        assert_eq!(resposta.body().as_ref(), b"0123456789");
        let cabecalhos = resposta.headers();
        assert_eq!(cabecalhos.get(header::CONTENT_TYPE).unwrap(), "image/png");
        assert_eq!(cabecalhos.get(header::CONTENT_LENGTH).unwrap(), "10");
        assert_eq!(cabecalhos.get(header::ACCEPT_RANGES).unwrap(), "bytes");
        assert_eq!(
            cabecalhos.get(header::X_CONTENT_TYPE_OPTIONS).unwrap(),
            "nosniff"
        );
        assert!(cabecalhos.get(header::CONTENT_RANGE).is_none());
    }

    #[test]
    fn resposta_parcial_devolve_a_fatia_e_content_range() {
        let resposta = montar(&corpo("video/mp4", b"0123456789"), false, Some("bytes=2-5"));
        assert_eq!(resposta.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(resposta.body().as_ref(), b"2345");
        let cabecalhos = resposta.headers();
        assert_eq!(cabecalhos.get(header::CONTENT_LENGTH).unwrap(), "4");
        assert_eq!(
            cabecalhos.get(header::CONTENT_RANGE).unwrap(),
            "bytes 2-5/10"
        );
        assert_eq!(cabecalhos.get(header::CONTENT_TYPE).unwrap(), "video/mp4");

        let resposta = montar(&corpo("video/mp4", b"0123456789"), false, Some("bytes=-3"));
        assert_eq!(resposta.body().as_ref(), b"789");
        assert_eq!(
            resposta.headers().get(header::CONTENT_RANGE).unwrap(),
            "bytes 7-9/10"
        );
    }

    #[test]
    fn intervalo_fora_do_corpo_responde_416_com_o_tamanho() {
        let resposta = montar(&corpo("video/mp4", b"0123456789"), false, Some("bytes=50-"));
        assert_eq!(resposta.status(), StatusCode::RANGE_NOT_SATISFIABLE);
        assert!(resposta.body().is_empty());
        assert_eq!(
            resposta.headers().get(header::CONTENT_RANGE).unwrap(),
            "bytes */10"
        );
    }

    #[test]
    fn head_devolve_so_cabecalhos_com_o_tamanho_real() {
        let resposta = montar(&corpo("image/jpeg", b"0123456789"), true, None);
        assert_eq!(resposta.status(), StatusCode::OK);
        assert!(resposta.body().is_empty());
        assert_eq!(
            resposta.headers().get(header::CONTENT_LENGTH).unwrap(),
            "10"
        );
    }

    #[tokio::test]
    async fn metodo_fora_de_get_e_head_responde_405_e_caminho_ruim_400() {
        let requisicao = Request::builder()
            .method(Method::POST)
            .uri("http://talune-cover.localhost/image%2F320%2Faa")
            .body(Vec::new())
            .unwrap();
        assert_eq!(
            atender(requisicao).await.status(),
            StatusCode::METHOD_NOT_ALLOWED
        );

        for uri in [
            "http://talune-cover.localhost/image%2F100%2Faa",
            "http://talune-cover.localhost/image%2F320%2Faa?x=1",
            "talune-cover://localhost/video%2Faa%2F%2Fbb",
            "http://talune-cover.localhost/",
        ] {
            let requisicao = Request::builder()
                .method(Method::GET)
                .uri(uri)
                .body(Vec::new())
                .unwrap();
            let resposta = atender(requisicao).await;
            assert_eq!(resposta.status(), StatusCode::BAD_REQUEST, "{uri}");
            assert!(resposta.body().is_empty());
        }
    }

    #[test]
    fn cache_do_ultimo_video_so_responde_para_a_mesma_chave() {
        let clipe = corpo("video/mp4", b"abc");
        guardar_video("cache/a", &clipe);
        assert_eq!(video_em_cache("cache/a").unwrap().bytes.as_slice(), b"abc");
        assert!(video_em_cache("cache/b").is_none());
    }
}
